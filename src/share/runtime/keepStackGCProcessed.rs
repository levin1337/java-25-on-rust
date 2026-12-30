/*
 * Port of OpenJDK 25 HotSpot KeepStackGCProcessedMark
 * (share/runtime/keepStackGCProcessed.hpp / keepStackGCProcessed.cpp)
 *
 * RAII guard used when inspecting a target thread's stack so its GC stack
 * watermark finishes processing and remains in a processed state for the
 * lifetime of the guard.
 */

use super::stackWatermark::StackWatermark;
use super::stackWatermarkKind::StackWatermarkKind;
use super::stackWatermarkSet::StackWatermarkSet;
use std::sync::Arc;

/// HotSpot `KeepStackGCProcessedMark` — RAII guard that ensures the target
/// thread's GC `StackWatermark` is fully processed and pinned for inspection.
pub struct KeepStackGCProcessedMark {
    watermark: Option<Arc<StackWatermark>>,
    active: bool,
}

impl KeepStackGCProcessedMark {
    /// Enters the guard on `set`, finishing GC stack processing for `frame_sps`.
    pub fn new(set: &StackWatermarkSet, frame_sps: Vec<usize>) -> Self {
        if let Some(wm) = set.get(StackWatermarkKind::Gc).cloned() {
            wm.enter_keep_processed();
            wm.finish_processing(frame_sps);
            Self {
                watermark: Some(wm),
                active: true,
            }
        } else {
            Self {
                watermark: None,
                active: false,
            }
        }
    }

    #[inline]
    pub fn is_active(&self) -> bool {
        self.active
    }

    /// Explicitly re-ensures processing is complete while the mark is held.
    pub fn finish_processing(&self, frame_sps: Vec<usize>) {
        if let Some(wm) = &self.watermark {
            wm.finish_processing(frame_sps);
        }
    }
}

impl Drop for KeepStackGCProcessedMark {
    fn drop(&mut self) {
        if self.active {
            if let Some(wm) = self.watermark.take() {
                wm.exit_keep_processed();
            }
            self.active = false;
        }
    }
}
