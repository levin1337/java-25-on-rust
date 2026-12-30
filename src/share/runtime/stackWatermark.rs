/*
 * Port of OpenJDK 25 HotSpot StackWatermark (share/runtime/stackWatermark.hpp / stackWatermark.cpp)
 *
 * Implements lazy incremental concurrent stack processing:
 *   - `StackWatermarkState`: lock-free packed `(epoch << 1) | is_done` word,
 *   - `StackWatermark`: per-thread watermark pointer (`_watermark`), epoch tracking,
 *     `start_processing`, `finish_processing`, `on_safepoint`, `before_unwind`,
 *     `after_unwind`, `process_one`, and frame safety checks (`is_frame_safe`).
 */

use super::stackWatermarkKind::StackWatermarkKind;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::sync::Mutex;

/// Lock-free state word combining `(epoch << 1) | is_done` (`StackWatermarkState`).
pub struct StackWatermarkState;

impl StackWatermarkState {
    #[inline]
    pub const fn is_done(state: u32) -> bool {
        (state & 1) != 0
    }

    #[inline]
    pub const fn epoch(state: u32) -> u32 {
        state >> 1
    }

    #[inline]
    pub const fn create(epoch: u32, is_done: bool) -> u32 {
        (epoch << 1) | (if is_done { 1 } else { 0 })
    }
}

/// Callback trait implemented by GC consumers of `StackWatermark`.
pub trait StackWatermarkProcessor: Send + Sync {
    /// Current global GC epoch id (`epoch_id()`).
    fn epoch_id(&self) -> u32;
    /// Processes a single frame at stack pointer `frame_sp` (`process()`).
    fn process_frame(&self, thread_id: u64, frame_sp: usize);
    /// Called once when lazy processing begins for a new epoch.
    fn on_start_processing(&self, _thread_id: u64) {}
}

/// Default no-op / counting processor for GC stack watermarks.
#[derive(Debug)]
pub struct DefaultGcWatermarkProcessor {
    epoch: AtomicU32,
    processed_frames: AtomicUsize,
}

impl DefaultGcWatermarkProcessor {
    pub const fn new(initial_epoch: u32) -> Self {
        Self {
            epoch: AtomicU32::new(initial_epoch),
            processed_frames: AtomicUsize::new(0),
        }
    }

    pub fn advance_epoch(&self) -> u32 {
        self.epoch.fetch_add(1, Ordering::AcqRel) + 1
    }

    pub fn processed_frames(&self) -> usize {
        self.processed_frames.load(Ordering::Acquire)
    }
}

impl StackWatermarkProcessor for DefaultGcWatermarkProcessor {
    fn epoch_id(&self) -> u32 {
        self.epoch.load(Ordering::Acquire)
    }

    fn process_frame(&self, _thread_id: u64, _frame_sp: usize) {
        self.processed_frames.fetch_add(1, Ordering::AcqRel);
    }
}

/// Iterator over unprocessed frame SPs for a `StackWatermark` (`StackWatermarkFramesIterator`).
#[derive(Debug, Clone, Default)]
pub struct StackWatermarkFramesIterator {
    /// Stack pointers of frames to process (innermost -> outermost).
    frame_sps: Vec<usize>,
    cursor: usize,
    caller_sp: usize,
    callee_sp: usize,
}

impl StackWatermarkFramesIterator {
    pub fn new(frame_sps: Vec<usize>) -> Self {
        Self {
            frame_sps,
            cursor: 0,
            caller_sp: 0,
            callee_sp: 0,
        }
    }

    #[inline]
    pub fn has_next(&self) -> bool {
        self.cursor < self.frame_sps.len()
    }

    pub fn next_sp(&mut self) -> Option<usize> {
        let sp = *self.frame_sps.get(self.cursor)?;
        self.callee_sp = self.caller_sp;
        self.caller_sp = sp;
        self.cursor += 1;
        Some(sp)
    }

    #[inline]
    pub fn caller(&self) -> usize {
        self.caller_sp
    }

    #[inline]
    pub fn callee(&self) -> usize {
        self.callee_sp
    }
}

/// HotSpot `StackWatermark` — manages lazy incremental stack processing for one thread.
pub struct StackWatermark {
    state: AtomicU32,
    watermark: AtomicUsize,
    thread_id: u64,
    kind: StackWatermarkKind,
    lock: Mutex<StackWatermarkFramesIterator>,
    processor: Box<dyn StackWatermarkProcessor>,
    keep_processed_depth: AtomicU32,
}

impl StackWatermark {
    pub fn new(
        thread_id: u64,
        kind: StackWatermarkKind,
        processor: Box<dyn StackWatermarkProcessor>,
    ) -> Self {
        let epoch = processor.epoch_id();
        Self {
            state: AtomicU32::new(StackWatermarkState::create(epoch, true)),
            watermark: AtomicUsize::new(0),
            thread_id,
            kind,
            lock: Mutex::new(StackWatermarkFramesIterator::default()),
            processor,
            keep_processed_depth: AtomicU32::new(0),
        }
    }

    #[inline]
    pub fn kind(&self) -> StackWatermarkKind {
        self.kind
    }

    #[inline]
    pub fn thread_id(&self) -> u64 {
        self.thread_id
    }

    #[inline]
    pub fn watermark(&self) -> usize {
        self.watermark.load(Ordering::Acquire)
    }

    #[inline]
    pub fn state(&self) -> u32 {
        self.state.load(Ordering::Acquire)
    }

    #[inline]
    pub fn epoch_id(&self) -> u32 {
        self.processor.epoch_id()
    }

    /// Returns true if processing has started for the current global epoch.
    #[inline]
    pub fn processing_started(&self) -> bool {
        StackWatermarkState::epoch(self.state()) == self.epoch_id()
    }

    /// Returns true if processing is completely finished for the current global epoch.
    #[inline]
    pub fn processing_completed(&self) -> bool {
        let s = self.state();
        StackWatermarkState::epoch(s) == self.epoch_id() && StackWatermarkState::is_done(s)
    }

    /// Returns true if a frame with frame pointer `fp` is safely above/below the watermark
    /// (already processed).
    #[inline]
    pub fn is_frame_safe(&self, fp: usize) -> bool {
        if self.processing_completed() {
            return true;
        }
        let wm = self.watermark();
        wm != 0 && fp < wm
    }

    /// Begins lazy processing for the current epoch with the thread's frame SP snapshot.
    pub fn start_processing(&self, frame_sps: Vec<usize>) {
        let mut iter = self.lock.lock().unwrap();
        let current_epoch = self.epoch_id();
        if StackWatermarkState::epoch(self.state()) == current_epoch {
            return;
        }
        self.processor.on_start_processing(self.thread_id);
        *iter = StackWatermarkFramesIterator::new(frame_sps);
        if !iter.has_next() {
            self.watermark.store(0, Ordering::Release);
            self.state.store(
                StackWatermarkState::create(current_epoch, true),
                Ordering::Release,
            );
            return;
        }
        self.state.store(
            StackWatermarkState::create(current_epoch, false),
            Ordering::Release,
        );
        // Process top frames incrementally to establish the initial watermark.
        self.process_one_locked(&mut iter, current_epoch);
    }

    /// Processes one more frame and advances the watermark pointer.
    pub fn process_one(&self) {
        let mut iter = self.lock.lock().unwrap();
        let current_epoch = self.epoch_id();
        if StackWatermarkState::epoch(self.state()) != current_epoch
            || StackWatermarkState::is_done(self.state())
        {
            return;
        }
        self.process_one_locked(&mut iter, current_epoch);
    }

    fn process_one_locked(&self, iter: &mut StackWatermarkFramesIterator, current_epoch: u32) {
        if let Some(sp) = iter.next_sp() {
            self.processor.process_frame(self.thread_id, sp);
            self.watermark.store(sp, Ordering::Release);
        }
        if !iter.has_next() {
            self.watermark.store(0, Ordering::Release);
            self.state.store(
                StackWatermarkState::create(current_epoch, true),
                Ordering::Release,
            );
        }
    }

    /// Processes all remaining frames on the stack for the current epoch (`finish_processing`).
    pub fn finish_processing(&self, frame_sps: Vec<usize>) {
        self.start_processing(frame_sps);
        let mut iter = self.lock.lock().unwrap();
        let current_epoch = self.epoch_id();
        while !StackWatermarkState::is_done(self.state()) {
            self.process_one_locked(&mut iter, current_epoch);
        }
    }

    /// Hook called when a thread polls a safepoint (`on_safepoint`).
    pub fn on_safepoint(&self, frame_sps: Vec<usize>) {
        if !self.processing_started() {
            self.start_processing(frame_sps);
        }
    }

    /// Hook called before unwinding a frame (`before_unwind`).
    pub fn before_unwind(&self) {
        self.process_one();
    }

    /// Hook called after unwinding a frame (`after_unwind`).
    pub fn after_unwind(&self) {
        self.process_one();
    }

    /// Reference-count increment used by `KeepStackGCProcessedMark`.
    pub fn enter_keep_processed(&self) {
        self.keep_processed_depth.fetch_add(1, Ordering::AcqRel);
    }

    /// Reference-count decrement used by `KeepStackGCProcessedMark`.
    pub fn exit_keep_processed(&self) {
        self.keep_processed_depth.fetch_sub(1, Ordering::AcqRel);
    }

    #[inline]
    pub fn is_keep_processed_active(&self) -> bool {
        self.keep_processed_depth.load(Ordering::Acquire) > 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    struct SharedEpochProcessor(Arc<DefaultGcWatermarkProcessor>);

    impl StackWatermarkProcessor for SharedEpochProcessor {
        fn epoch_id(&self) -> u32 {
            self.0.epoch_id()
        }
        fn process_frame(&self, thread_id: u64, frame_sp: usize) {
            self.0.process_frame(thread_id, frame_sp);
        }
    }

    #[test]
    fn test_stack_watermark_state_encoding() {
        let s = StackWatermarkState::create(42, false);
        assert_eq!(StackWatermarkState::epoch(s), 42);
        assert!(!StackWatermarkState::is_done(s));

        let done = StackWatermarkState::create(42, true);
        assert_eq!(StackWatermarkState::epoch(done), 42);
        assert!(StackWatermarkState::is_done(done));
    }

    #[test]
    fn test_stack_watermark_incremental_processing() {
        let proc = Arc::new(DefaultGcWatermarkProcessor::new(1));
        let wm = StackWatermark::new(10, StackWatermarkKind::Gc, Box::new(SharedEpochProcessor(proc.clone())));
        assert!(wm.processing_completed());

        // Advance global GC epoch -> watermark is now outdated
        proc.advance_epoch();
        assert!(!wm.processing_started());
        assert!(!wm.processing_completed());

        // Start lazy processing with 3 frames
        wm.start_processing(vec![0x1000, 0x1080, 0x1100]);
        assert!(wm.processing_started());
        assert!(!wm.processing_completed());
        assert_eq!(wm.watermark(), 0x1000);
        assert_eq!(proc.processed_frames(), 1);

        // Unwind triggers incremental processing
        wm.on_safepoint(vec![]);
        wm.before_unwind();
        assert_eq!(wm.watermark(), 0x1080);
        assert_eq!(proc.processed_frames(), 2);

        wm.after_unwind();
        assert!(wm.processing_completed());
        assert_eq!(wm.watermark(), 0);
        assert_eq!(proc.processed_frames(), 3);
    }
}
