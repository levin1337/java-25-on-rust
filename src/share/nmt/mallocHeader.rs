/*
 * Port of OpenJDK 25 HotSpot MallocHeader
 * (share/nmt/mallocHeader.hpp / mallocHeader.cpp)
 */

/// 16-byte NMT malloc header with head/tail corruption canaries (`MallocHeader`).
#[repr(C, align(16))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MallocHeader {
    pub size: usize,
    pub mst_marker: u32,
    pub mem_tag: u8,
    pub alt_canary: u8,
    pub canary: u16,
}

impl MallocHeader {
    pub const LIVE_CANARY: u16 = 0xFA1F;
    pub const DEAD_CANARY: u16 = 0xDE1F;
    pub const FOOTER_CANARY: u16 = 0xF01F;

    pub const fn new(size: usize, mem_tag: u8, mst_marker: u32) -> Self {
        Self {
            size,
            mst_marker,
            mem_tag,
            alt_canary: 0xAA,
            canary: Self::LIVE_CANARY,
        }
    }

    pub const fn is_live(&self) -> bool {
        self.canary == Self::LIVE_CANARY
    }

    pub fn mark_dead(&mut self) {
        self.canary = Self::DEAD_CANARY;
    }
}
