/*
 * Port of OpenJDK 25 HotSpot ContinuationHelper
 * (share/runtime/continuationHelper.hpp / continuationHelper.inline.hpp)
 *
 * Frame classification and layout helpers used during Project Loom freeze and
 * thaw: distinguishing interpreted, compiled, stub, and native frames, and
 * computing frame sizes, argument sizes, and return-PC patching metadata.
 */

use super::frame::{Frame, FrameType};

/// Descriptor of a single frame's serialized layout in a `StackChunkOop`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChunkFrameHeader {
    /// Word offset of this frame within `StackChunkOop::data()`.
    pub sp_offset: usize,
    /// Total word length of this frame (header + locals + operand stack).
    pub frame_words: usize,
    /// Number of argument words shared with the caller.
    pub argsize_words: usize,
    /// Saved return PC / bytecode index.
    pub pc: u64,
    /// Frame kind tag (0 = interpreted, 1 = compiled, 2 = stub).
    pub kind_tag: u8,
}

impl ChunkFrameHeader {
    pub const KIND_INTERPRETED: u8 = 0;
    pub const KIND_COMPILED: u8 = 1;
    pub const KIND_STUB: u8 = 2;

    /// Number of `u64` header words written before the frame payload.
    pub const HEADER_WORDS: usize = 3;

    /// Encodes this header into 3 `u64` words for storage in `StackChunkOop`.
    pub fn encode(&self) -> [u64; Self::HEADER_WORDS] {
        let meta = ((self.frame_words as u64) << 32)
            | ((self.argsize_words as u64 & 0x00FF_FFFF) << 8)
            | (self.kind_tag as u64);
        [meta, self.pc, self.sp_offset as u64]
    }

    /// Decodes a `ChunkFrameHeader` from a 3-word slice.
    pub fn decode(words: &[u64]) -> Option<Self> {
        if words.len() < Self::HEADER_WORDS {
            return None;
        }
        let meta = words[0];
        let frame_words = (meta >> 32) as usize;
        let argsize_words = ((meta >> 8) & 0x00FF_FFFF) as usize;
        let kind_tag = (meta & 0xFF) as u8;
        if frame_words < Self::HEADER_WORDS {
            return None;
        }
        Some(Self {
            sp_offset: words[2] as usize,
            frame_words,
            argsize_words,
            pc: words[1],
            kind_tag,
        })
    }

    #[inline]
    pub fn is_interpreted(&self) -> bool {
        self.kind_tag == Self::KIND_INTERPRETED
    }

    #[inline]
    pub fn is_compiled(&self) -> bool {
        self.kind_tag == Self::KIND_COMPILED
    }

    #[inline]
    pub fn is_stub(&self) -> bool {
        self.kind_tag == Self::KIND_STUB
    }
}

/// HotSpot `ContinuationHelper` — static frame utilities for freeze/thaw.
pub struct ContinuationHelper;

impl ContinuationHelper {
    /// Returns true if `frame` is a runtime stub frame.
    #[inline]
    pub fn is_stub(frame: &Frame) -> bool {
        matches!(
            frame.frame_type(),
            FrameType::StubFrame | FrameType::AdapterFrame | FrameType::UpcallStubFrame
        )
    }

    /// Returns true if `frame` pins the continuation (native or JNI entry frame).
    #[inline]
    pub fn is_pinning_frame(frame: &Frame) -> bool {
        frame.is_native || matches!(frame.frame_type(), FrameType::EntryFrame)
    }

    /// Maps a `FrameType` to a serialized `ChunkFrameHeader` kind tag.
    #[inline]
    pub fn kind_tag_for(kind: FrameType) -> u8 {
        match kind {
            FrameType::InterpreterFrame => ChunkFrameHeader::KIND_INTERPRETED,
            FrameType::CompiledFrame => ChunkFrameHeader::KIND_COMPILED,
            _ => ChunkFrameHeader::KIND_STUB,
        }
    }

    /// Computes aligned stack size in words (16-byte / 2-word aligned on x86_64/aarch64).
    #[inline]
    pub fn align_frame_words(words: usize) -> usize {
        (words + 1) & !1
    }

    /// Patches the return PC in an encoded frame header slice.
    pub fn patch_return_pc(header_words: &mut [u64], new_pc: u64) {
        if header_words.len() >= 2 {
            header_words[1] = new_pc;
        }
    }
}
