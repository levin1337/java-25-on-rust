/*
 * Port of OpenJDK 25 HotSpot StackWatermarkSet
 * (share/runtime/stackWatermarkSet.hpp / stackWatermarkSet.cpp)
 *
 * Per-thread registry managing all active `StackWatermark` instances (e.g. GC)
 * and dispatching safepoint, unwind, and full-stack processing hooks.
 */

use super::stackWatermark::StackWatermark;
use super::stackWatermarkKind::StackWatermarkKind;
use std::sync::Arc;

/// HotSpot `StackWatermarkSet` — attached to each `JavaThread`.
#[derive(Default)]
pub struct StackWatermarkSet {
    watermarks: Vec<Arc<StackWatermark>>,
}

impl StackWatermarkSet {
    pub fn new() -> Self {
        Self {
            watermarks: Vec::new(),
        }
    }

    /// Registers a `StackWatermark` on this thread (`add_watermark`).
    pub fn add_watermark(&mut self, wm: Arc<StackWatermark>) {
        self.watermarks.push(wm);
    }

    /// Looks up the watermark of a given `StackWatermarkKind`.
    pub fn get(&self, kind: StackWatermarkKind) -> Option<&Arc<StackWatermark>> {
        self.watermarks.iter().find(|w| w.kind() == kind)
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.watermarks.is_empty()
    }

    /// Starts lazy processing for the specified kind.
    pub fn start_processing(&self, kind: StackWatermarkKind, frame_sps: Vec<usize>) {
        if let Some(wm) = self.get(kind) {
            wm.start_processing(frame_sps);
        }
    }

    /// Finishes processing all frames for the specified kind.
    pub fn finish_processing(&self, kind: StackWatermarkKind, frame_sps: Vec<usize>) {
        if let Some(wm) = self.get(kind) {
            wm.finish_processing(frame_sps);
        }
    }

    /// Dispatches `on_safepoint` to every registered watermark.
    pub fn on_safepoint(&self, frame_sps: &[usize]) {
        for wm in &self.watermarks {
            wm.on_safepoint(frame_sps.to_vec());
        }
    }

    /// Dispatches `before_unwind` to every registered watermark.
    pub fn before_unwind(&self) {
        for wm in &self.watermarks {
            wm.before_unwind();
        }
    }

    /// Dispatches `after_unwind` to every registered watermark.
    pub fn after_unwind(&self) {
        for wm in &self.watermarks {
            wm.after_unwind();
        }
    }

    /// Returns the lowest active (non-zero) watermark address across all kinds,
    /// used by JIT poll/return barriers (`lowest_watermark`).
    pub fn lowest_watermark(&self) -> usize {
        self.watermarks
            .iter()
            .map(|w| w.watermark())
            .filter(|&addr| addr != 0)
            .min()
            .unwrap_or(0)
    }

    /// Returns true if all registered watermarks have completed processing for
    /// their current epochs.
    pub fn all_processing_completed(&self) -> bool {
        self.watermarks.iter().all(|w| w.processing_completed())
    }
}
