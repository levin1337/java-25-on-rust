/*
 * Port of OpenJDK 25 HotSpot StackFrameStream
 * (share/runtime/stackFrameStream.hpp / stackFrameStream.cpp)
 *
 * Iterates physical stack frames of a `JavaThread` from innermost to outermost
 * while maintaining a `RegisterMap`.
 */

use super::frame::Frame;
use super::registerMap::{ProcessFrames, RegisterMap, UpdateMap, WalkContinuation};

/// HotSpot `StackFrameStream` — cursor over physical `Frame`s paired with a `RegisterMap`.
#[derive(Debug, Clone)]
pub struct StackFrameStream {
    frames: Vec<Frame>,
    index: usize,
    reg_map: RegisterMap,
}

impl StackFrameStream {
    /// Creates a `StackFrameStream` over a snapshot of physical frames (innermost first).
    pub fn new(
        thread_id: u64,
        frames: Vec<Frame>,
        update: bool,
        process_frames: bool,
    ) -> Self {
        let reg_map = RegisterMap::new(
            thread_id,
            if update {
                UpdateMap::Include
            } else {
                UpdateMap::Skip
            },
            if process_frames {
                ProcessFrames::Include
            } else {
                ProcessFrames::Skip
            },
            WalkContinuation::Include,
        );
        Self {
            frames,
            index: 0,
            reg_map,
        }
    }

    #[inline]
    pub fn is_done(&self) -> bool {
        self.index >= self.frames.len()
    }

    #[inline]
    pub fn current(&self) -> Option<&Frame> {
        self.frames.get(self.index)
    }

    #[inline]
    pub fn current_mut(&mut self) -> Option<&mut Frame> {
        self.frames.get_mut(self.index)
    }

    #[inline]
    pub fn next(&mut self) {
        if !self.is_done() {
            self.index += 1;
        }
    }

    #[inline]
    pub fn register_map(&self) -> &RegisterMap {
        &self.reg_map
    }

    #[inline]
    pub fn register_map_mut(&mut self) -> &mut RegisterMap {
        &mut self.reg_map
    }

    #[inline]
    pub fn remaining(&self) -> usize {
        self.frames.len().saturating_sub(self.index)
    }
}
