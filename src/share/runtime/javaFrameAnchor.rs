/*
 * Port of OpenJDK 25 HotSpot JavaFrameAnchor (share/runtime/javaFrameAnchor.hpp)
 *
 * Encapsulates the machine/OS-dependent part of a JavaThread's last Java frame
 * anchor (`_last_Java_sp`, `_last_Java_pc`, `_last_Java_fp`) used when
 * transitioning between Java and native/VM code so stack walkers and GC can
 * safely locate the last walkable Java frame.
 */

use std::sync::atomic::{AtomicUsize, Ordering};

/// HotSpot `JavaFrameAnchor` — marks the boundary between Java frames and
/// native/VM frames on a thread's execution stack.
#[derive(Debug)]
pub struct JavaFrameAnchor {
    /// Stack pointer of the last Java frame (`_last_Java_sp`), 0 when none.
    last_java_sp: AtomicUsize,
    /// Program counter of the last Java frame (`_last_Java_pc`), 0 when unset.
    last_java_pc: AtomicUsize,
    /// Frame pointer of the last Java frame (`_last_Java_fp`), 0 when unset.
    last_java_fp: AtomicUsize,
}

impl JavaFrameAnchor {
    /// Creates an empty (cleared) `JavaFrameAnchor`.
    pub const fn new() -> Self {
        Self {
            last_java_sp: AtomicUsize::new(0),
            last_java_pc: AtomicUsize::new(0),
            last_java_fp: AtomicUsize::new(0),
        }
    }

    /// Creates an anchor populated from another anchor (`JavaFrameAnchor(src)`).
    pub fn from_anchor(src: &JavaFrameAnchor) -> Self {
        let anchor = Self::new();
        anchor.copy(src);
        anchor
    }

    /// Clears all anchor fields (must be called in order: sp first with release
    /// barrier so readers never observe partial state).
    pub fn clear(&self) {
        self.last_java_sp.store(0, Ordering::Release);
        self.last_java_fp.store(0, Ordering::Relaxed);
        self.last_java_pc.store(0, Ordering::Relaxed);
    }

    /// Copies fields from `src` in HotSpot's required ordering:
    /// clear sp first, copy fp/pc, then publish sp with release semantics.
    pub fn copy(&self, src: &JavaFrameAnchor) {
        self.last_java_sp.store(0, Ordering::Release);
        self.last_java_fp
            .store(src.last_java_fp.load(Ordering::Acquire), Ordering::Relaxed);
        self.last_java_pc
            .store(src.last_java_pc.load(Ordering::Acquire), Ordering::Relaxed);
        self.last_java_sp
            .store(src.last_java_sp.load(Ordering::Acquire), Ordering::Release);
    }

    /// Invalidates the anchor by zeroing `_last_Java_sp` (`zap`).
    #[inline]
    pub fn zap(&self) {
        self.last_java_sp.store(0, Ordering::Release);
    }

    /// Returns true if `_last_Java_sp != nullptr`.
    #[inline]
    pub fn has_last_java_frame(&self) -> bool {
        self.last_java_sp.load(Ordering::Acquire) != 0
    }

    /// Returns true if the anchor is walkable (both sp and pc are valid).
    #[inline]
    pub fn walkable(&self) -> bool {
        self.has_last_java_frame() && self.last_java_pc.load(Ordering::Acquire) != 0
    }

    /// Ensures the anchor is walkable by capturing a valid pc if missing.
    pub fn make_walkable(&self, fallback_pc: usize) {
        if self.has_last_java_frame() && self.last_java_pc.load(Ordering::Acquire) == 0 {
            self.last_java_pc.store(fallback_pc, Ordering::Release);
        }
    }

    /// Sets `_last_Java_sp`, `_last_Java_fp`, and `_last_Java_pc` atomically in
    /// publication order (`pc` and `fp` before `sp`).
    pub fn set_last_java_frame(&self, sp: usize, fp: usize, pc: usize) {
        self.last_java_fp.store(fp, Ordering::Relaxed);
        self.last_java_pc.store(pc, Ordering::Relaxed);
        self.last_java_sp.store(sp, Ordering::Release);
    }

    #[inline]
    pub fn last_java_sp(&self) -> usize {
        self.last_java_sp.load(Ordering::Acquire)
    }

    #[inline]
    pub fn set_last_java_sp(&self, sp: usize) {
        self.last_java_sp.store(sp, Ordering::Release);
    }

    #[inline]
    pub fn last_java_pc(&self) -> usize {
        self.last_java_pc.load(Ordering::Acquire)
    }

    #[inline]
    pub fn set_last_java_pc(&self, pc: usize) {
        self.last_java_pc.store(pc, Ordering::Release);
    }

    #[inline]
    pub fn last_java_fp(&self) -> usize {
        self.last_java_fp.load(Ordering::Acquire)
    }

    #[inline]
    pub fn set_last_java_fp(&self, fp: usize) {
        self.last_java_fp.store(fp, Ordering::Release);
    }
}

impl Default for JavaFrameAnchor {
    fn default() -> Self {
        Self::new()
    }
}

impl Clone for JavaFrameAnchor {
    fn clone(&self) -> Self {
        Self::from_anchor(self)
    }
}
