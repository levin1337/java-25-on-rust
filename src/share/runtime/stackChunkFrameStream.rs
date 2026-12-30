/*
 * Port of OpenJDK 25 HotSpot StackChunkFrameStream
 * (share/runtime/stackChunkFrameStream.hpp / stackChunkFrameStream.inline.hpp)
 *
 * Iterates serialized frames inside a `StackChunkOop` for Project Loom thaw,
 * stack walking, and GC oop scanning.
 */

use super::continuationHelper::ChunkFrameHeader;
use crate::share::oops::stackChunkOop::StackChunkOop;

/// Frame filter mode matching HotSpot `ChunkFrames` enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChunkFrames {
    /// Chunk may contain both interpreted and compiled frames.
    Mixed,
    /// Chunk contains only compiled frames (fast path).
    CompiledOnly,
}

/// HotSpot `StackChunkFrameStream` — cursor walking `ChunkFrameHeader`-delimited
/// frames stored inside a `StackChunkOop`.
#[derive(Debug, Clone)]
pub struct StackChunkFrameStream<'a> {
    chunk: &'a StackChunkOop,
    mode: ChunkFrames,
    /// Current word cursor into `chunk.data()`.
    sp: usize,
    /// Current decoded frame header, if not done.
    current: Option<ChunkFrameHeader>,
}

impl<'a> StackChunkFrameStream<'a> {
    /// Creates a new `StackChunkFrameStream` starting at word offset 0 of `chunk`.
    pub fn new(chunk: &'a StackChunkOop, mode: ChunkFrames) -> Self {
        let mut stream = Self {
            chunk,
            mode,
            sp: 0,
            current: None,
        };
        stream.decode_current();
        stream
    }

    fn decode_current(&mut self) {
        let data = self.chunk.data();
        if self.sp >= data.len() {
            self.current = None;
            return;
        }
        self.current = ChunkFrameHeader::decode(&data[self.sp..]);
    }

    #[inline]
    pub fn mode(&self) -> ChunkFrames {
        self.mode
    }

    #[inline]
    pub fn is_done(&self) -> bool {
        self.current.is_none()
    }

    #[inline]
    pub fn sp(&self) -> usize {
        self.sp
    }

    #[inline]
    pub fn current(&self) -> Option<&ChunkFrameHeader> {
        self.current.as_ref()
    }

    /// Returns the payload words (excluding the 3-word header) of the current frame.
    pub fn current_payload(&self) -> Option<&'a [u64]> {
        let hdr = self.current.as_ref()?;
        let start = self.sp + ChunkFrameHeader::HEADER_WORDS;
        let end = (self.sp + hdr.frame_words).min(self.chunk.data().len());
        if start <= end {
            Some(&self.chunk.data()[start..end])
        } else {
            None
        }
    }

    #[inline]
    pub fn is_interpreted(&self) -> bool {
        self.current
            .as_ref()
            .map(|h| h.is_interpreted())
            .unwrap_or(false)
    }

    #[inline]
    pub fn is_compiled(&self) -> bool {
        self.current
            .as_ref()
            .map(|h| h.is_compiled())
            .unwrap_or(false)
    }

    #[inline]
    pub fn is_stub(&self) -> bool {
        self.current.as_ref().map(|h| h.is_stub()).unwrap_or(false)
    }

    #[inline]
    pub fn frame_size(&self) -> usize {
        self.current.as_ref().map(|h| h.frame_words).unwrap_or(0)
    }

    #[inline]
    pub fn pc(&self) -> u64 {
        self.current.as_ref().map(|h| h.pc).unwrap_or(0)
    }

    /// Advances the stream to the next frame in the chunk.
    pub fn next(&mut self) {
        if let Some(hdr) = self.current {
            self.sp = self.sp.saturating_add(hdr.frame_words);
            self.decode_current();
        }
    }

    /// Visits every word in the current frame's payload (used by GC oop scanners).
    pub fn iterate_payload_words<F: FnMut(usize, u64)>(&self, mut f: F) {
        if let Some(payload) = self.current_payload() {
            for (idx, &word) in payload.iter().enumerate() {
                f(idx, word);
            }
        }
    }
}
