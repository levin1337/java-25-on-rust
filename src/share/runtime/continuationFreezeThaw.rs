/*
 * Port of OpenJDK 25 HotSpot continuationFreezeThaw
 * (share/runtime/continuationFreezeThaw.cpp)
 *
 * Implements the Project Loom virtual-thread freeze and thaw state machine:
 *   - `FreezeBase` / `Freeze` — validates pinning (native frames, critical
 *     sections, held monitors), allocates or extends a `StackChunkOop`, and
 *     serializes carrier stack frames into the chunk.
 *   - `ThawBase` / `Thaw` — deserializes frames from a `StackChunkOop` back
 *     onto the carrier thread stack (top-frame, return-barrier, or exception).
 */

use super::continuation::{FreezeResult, ThawKind};
use super::continuationHelper::{ChunkFrameHeader, ContinuationHelper};
use super::continuationWrapper::ContinuationWrapper;
use super::frame::FrameType;
use super::stackChunkFrameStream::{ChunkFrames, StackChunkFrameStream};
use crate::share::oops::stackChunkOop::StackChunkOop;

/// Freeze execution mode matching HotSpot's `Freeze` template parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FreezeMode {
    /// Normal voluntary yield (`Continuation.yield`).
    Normal,
    /// Forced preemption at a safepoint or monitor contention (`preempt`).
    Preempt,
}

/// One live carrier frame snapshot submitted to `Freeze`.
#[derive(Debug, Clone)]
pub struct CarrierFrame {
    pub kind: FrameType,
    pub pc: u64,
    pub argsize_words: usize,
    pub is_native: bool,
    pub holds_monitor: bool,
    pub payload: Vec<u64>,
}

/// HotSpot `FreezeBase` / `Freeze` state machine.
pub struct Freeze {
    mode: FreezeMode,
    pin_count: u32,
    in_critical_section: bool,
    frozen_frames: usize,
    frozen_words: usize,
}

impl Freeze {
    pub fn new(mode: FreezeMode, pin_count: u32, in_critical_section: bool) -> Self {
        Self {
            mode,
            pin_count,
            in_critical_section,
            frozen_frames: 0,
            frozen_words: 0,
        }
    }

    #[inline]
    pub fn mode(&self) -> FreezeMode {
        self.mode
    }

    #[inline]
    pub fn frozen_frames(&self) -> usize {
        self.frozen_frames
    }

    #[inline]
    pub fn frozen_words(&self) -> usize {
        self.frozen_words
    }

    /// Freezes `frames` (innermost first) into `cont`'s tail `StackChunkOop`.
    pub fn try_freeze(
        &mut self,
        cont: &mut ContinuationWrapper,
        frames: &[CarrierFrame],
        chunk_capacity_words: usize,
    ) -> FreezeResult {
        if self.in_critical_section {
            return FreezeResult::FreezePinnedCriticalSection;
        }
        if self.pin_count > 0 {
            return FreezeResult::FreezePinnedNative;
        }
        for f in frames {
            if f.is_native || f.kind == FrameType::EntryFrame {
                return FreezeResult::FreezePinnedNative;
            }
            if f.holds_monitor {
                return FreezeResult::FreezePinnedMonitor;
            }
        }

        let mut chunk = cont
            .take_tail()
            .unwrap_or_else(|| StackChunkOop::new(chunk_capacity_words));

        let mut has_interpreted = chunk.has_interpreted_frames();
        let mut max_thaw_words = chunk.max_thawing_size();

        for frame in frames {
            let sp_offset = chunk.size();
            let frame_words = ChunkFrameHeader::HEADER_WORDS + frame.payload.len();
            let kind_tag = ContinuationHelper::kind_tag_for(frame.kind);
            if kind_tag == ChunkFrameHeader::KIND_INTERPRETED {
                has_interpreted = true;
            }
            let hdr = ChunkFrameHeader {
                sp_offset,
                frame_words,
                argsize_words: frame.argsize_words,
                pc: frame.pc,
                kind_tag,
            };
            let encoded = hdr.encode();
            if chunk.push_words(&encoded).is_err() || chunk.push_words(&frame.payload).is_err() {
                cont.set_tail(Some(chunk));
                return FreezeResult::FreezeException;
            }
            self.frozen_frames += 1;
            self.frozen_words += frame_words;
            max_thaw_words += frame_words;
        }

        if let Some(top) = frames.first() {
            chunk.set_pc(top.pc);
            chunk.set_argsize(top.argsize_words);
        }
        chunk.set_max_thawing_size(max_thaw_words);

        let mut flags = chunk.flags();
        if has_interpreted {
            flags |= StackChunkOop::FLAG_HAS_INTERPRETED_FRAMES;
        }
        if self.mode == FreezeMode::Preempt {
            flags |= StackChunkOop::FLAG_PREEMPTED;
            cont.set_preempted(true);
        }
        chunk.set_flags(flags);
        cont.set_tail(Some(chunk));

        FreezeResult::FreezeOk
    }
}

/// Deserialized frame recovered by `Thaw`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThawedFrame {
    pub header: ChunkFrameHeader,
    pub payload: Vec<u64>,
}

/// HotSpot `ThawBase` / `Thaw` state machine.
pub struct Thaw {
    kind: ThawKind,
    thawed_frames: usize,
    thawed_words: usize,
}

impl Thaw {
    pub fn new(kind: ThawKind) -> Self {
        Self {
            kind,
            thawed_frames: 0,
            thawed_words: 0,
        }
    }

    #[inline]
    pub fn kind(&self) -> ThawKind {
        self.kind
    }

    #[inline]
    pub fn thawed_frames(&self) -> usize {
        self.thawed_frames
    }

    #[inline]
    pub fn thawed_words(&self) -> usize {
        self.thawed_words
    }

    /// Thaws frames from `cont`'s tail `StackChunkOop`.
    /// When `kind == ThawKind::ThawReturnBarrier`, thaws at most `max_frames`
    /// frames incrementally; otherwise thaws all frames in the chunk.
    pub fn thaw(
        &mut self,
        cont: &mut ContinuationWrapper,
        max_frames: Option<usize>,
    ) -> Vec<ThawedFrame> {
        let Some(chunk) = cont.tail() else {
            return Vec::new();
        };
        let mode = if chunk.has_interpreted_frames() {
            ChunkFrames::Mixed
        } else {
            ChunkFrames::CompiledOnly
        };
        let mut stream = StackChunkFrameStream::new(chunk, mode);
        let mut out = Vec::new();
        let limit = max_frames.unwrap_or(usize::MAX);

        while !stream.is_done() && out.len() < limit {
            if let Some(hdr) = stream.current().copied() {
                let payload = stream.current_payload().unwrap_or(&[]).to_vec();
                self.thawed_frames += 1;
                self.thawed_words += hdr.frame_words;
                out.push(ThawedFrame {
                    header: hdr,
                    payload,
                });
            }
            stream.next();
        }

        // If all frames were thawed, clear the chunk.
        if stream.is_done() {
            if let Some(c) = cont.tail_mut() {
                c.clear();
            }
            cont.set_preempted(false);
        }

        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::share::oops::oop::Oop;

    #[test]
    fn test_freeze_and_thaw_roundtrip() {
        let mut cont = ContinuationWrapper::new(1, Oop::Instance(0x100), None, None);
        let frames = vec![
            CarrierFrame {
                kind: FrameType::InterpreterFrame,
                pc: 0xDEAD_0001,
                argsize_words: 2,
                is_native: false,
                holds_monitor: false,
                payload: vec![10, 20, 30],
            },
            CarrierFrame {
                kind: FrameType::CompiledFrame,
                pc: 0xDEAD_0002,
                argsize_words: 1,
                is_native: false,
                holds_monitor: false,
                payload: vec![40, 50],
            },
        ];

        let mut freezer = Freeze::new(FreezeMode::Normal, 0, false);
        assert_eq!(
            freezer.try_freeze(&mut cont, &frames, 128),
            FreezeResult::FreezeOk
        );
        assert_eq!(freezer.frozen_frames(), 2);
        assert!(!cont.is_empty());

        let mut thawer = Thaw::new(ThawKind::ThawTop);
        let thawed = thawer.thaw(&mut cont, None);
        assert_eq!(thawed.len(), 2);
        assert_eq!(thawed[0].header.pc, 0xDEAD_0001);
        assert_eq!(thawed[0].payload, vec![10, 20, 30]);
        assert_eq!(thawed[1].header.pc, 0xDEAD_0002);
        assert_eq!(thawed[1].payload, vec![40, 50]);
        assert!(cont.is_empty());
    }

    #[test]
    fn test_freeze_pinning_checks() {
        let mut cont = ContinuationWrapper::new(1, Oop::Instance(0x200), None, None);
        let monitor_frame = vec![CarrierFrame {
            kind: FrameType::InterpreterFrame,
            pc: 1,
            argsize_words: 0,
            is_native: false,
            holds_monitor: true,
            payload: vec![],
        }];
        let mut freezer = Freeze::new(FreezeMode::Normal, 0, false);
        assert_eq!(
            freezer.try_freeze(&mut cont, &monitor_frame, 64),
            FreezeResult::FreezePinnedMonitor
        );
    }
}
