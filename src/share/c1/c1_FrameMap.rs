/*
 * Port of OpenJDK 25 HotSpot c1_FrameMap
 * (share/c1/c1_FrameMap.hpp / c1_FrameMap.cpp)
 */

/// C1 compiled stack frame layout (`FrameMap`).
#[derive(Clone, Debug)]
pub struct FrameMap {
    pub num_spills: usize,
    pub num_monitors: usize,
    pub reserved_argument_area_size: usize,
    pub framesize_in_words: usize,
    finalized: bool,
}

impl FrameMap {
    pub const STACK_ALIGNMENT_BYTES: usize = 16;

    pub fn new(num_monitors: usize) -> Self {
        Self {
            num_spills: 0,
            num_monitors,
            reserved_argument_area_size: 0,
            framesize_in_words: 0,
            finalized: false,
        }
    }

    pub fn update_reserved_argument_area_size(&mut self, bytes: usize) {
        if bytes > self.reserved_argument_area_size {
            self.reserved_argument_area_size = bytes;
        }
    }

    pub fn finalize(&mut self, num_spills: usize) {
        self.num_spills = num_spills;
        let raw_bytes = self.reserved_argument_area_size + num_spills * 8 + self.num_monitors * 16 + 16;
        let aligned = (raw_bytes + Self::STACK_ALIGNMENT_BYTES - 1) & !(Self::STACK_ALIGNMENT_BYTES - 1);
        self.framesize_in_words = aligned / 8;
        self.finalized = true;
    }

    pub fn is_finalized(&self) -> bool {
        self.finalized
    }

    pub fn framesize(&self) -> usize {
        self.framesize_in_words
    }

    pub fn sp_offset_for_spill(&self, spill_ix: usize) -> usize {
        self.reserved_argument_area_size + spill_ix * 8
    }

    pub fn sp_offset_for_monitor_lock(&self, monitor_ix: usize) -> usize {
        self.reserved_argument_area_size + self.num_spills * 8 + monitor_ix * 16
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_map_aligns_to_16_bytes() {
        let mut fm = FrameMap::new(1);
        fm.update_reserved_argument_area_size(32);
        fm.finalize(3);
        assert!(fm.is_finalized());
        assert_eq!((fm.framesize() * 8) % 16, 0);
    }
}
