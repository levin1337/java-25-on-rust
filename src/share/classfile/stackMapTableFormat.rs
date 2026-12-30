/*
 * Port of OpenJDK 25 HotSpot StackMapTableFormat
 * (share/classfile/stackMapTableFormat.hpp)
 *
 * Binary StackMapTable frame tags & verification_type_info tags per JVMS 4.7.4.
 */

pub const ITEM_TOP: u8 = 0;
pub const ITEM_INTEGER: u8 = 1;
pub const ITEM_FLOAT: u8 = 2;
pub const ITEM_DOUBLE: u8 = 3;
pub const ITEM_LONG: u8 = 4;
pub const ITEM_NULL: u8 = 5;
pub const ITEM_UNINITIALIZED_THIS: u8 = 6;
pub const ITEM_OBJECT: u8 = 7;
pub const ITEM_UNINITIALIZED: u8 = 8;

/// JVMS 4.7.4 stack_map_frame tag classifier (`stack_map_frame`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StackMapFrameKind {
    SameFrame(u8),
    SameLocals1StackItemFrame(u8),
    SameLocals1StackItemFrameExtended,
    ChopFrame(u8),
    SameFrameExtended,
    AppendFrame(u8),
    FullFrame,
    Reserved(u8),
}

pub fn classify_frame_tag(tag: u8) -> StackMapFrameKind {
    match tag {
        0..=63 => StackMapFrameKind::SameFrame(tag),
        64..=127 => StackMapFrameKind::SameLocals1StackItemFrame(tag - 64),
        247 => StackMapFrameKind::SameLocals1StackItemFrameExtended,
        248..=250 => StackMapFrameKind::ChopFrame(251 - tag),
        251 => StackMapFrameKind::SameFrameExtended,
        252..=254 => StackMapFrameKind::AppendFrame(tag - 251),
        255 => StackMapFrameKind::FullFrame,
        other => StackMapFrameKind::Reserved(other),
    }
}
