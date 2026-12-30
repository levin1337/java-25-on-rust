/*
 * Port of OpenJDK 25 HotSpot FakeRttiSupport
 * (share/utilities/fakeRttiSupport.hpp)
 */

/// Tag-bitset runtime type check helper (`FakeRttiSupport<Base, TagType>`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FakeRttiSupport {
    concrete_tag: u32,
    tag_set: u64,
}

impl FakeRttiSupport {
    pub const fn new(concrete_tag: u32) -> Self {
        Self {
            concrete_tag,
            tag_set: 1u64 << (concrete_tag & 63),
        }
    }

    pub fn add_tag(&mut self, tag: u32) {
        self.tag_set |= 1u64 << (tag & 63);
    }

    pub const fn has_tag(self, tag: u32) -> bool {
        (self.tag_set & (1u64 << (tag & 63))) != 0
    }

    pub const fn concrete_tag(self) -> u32 {
        self.concrete_tag
    }
}
