/*
 * Port of OpenJDK 25 HotSpot RegisterMap (share/runtime/registerMap.hpp / registerMap.cpp)
 *
 * Companion structure used during stack traversal to track callee-saved
 * register spill locations, outgoing argument oop inclusion, stack watermark
 * processing flags, and continuation StackChunk transitions.
 */

use crate::share::oops::stackChunkOop::StackChunkOop;

/// Number of architectural VM registers tracked by `RegisterMap` (x86_64/aarch64 ceiling).
pub const REG_COUNT: usize = 256;
pub const LOCATION_VALID_TYPE_SIZE: usize = 64;
pub const LOCATION_VALID_SIZE: usize =
    (REG_COUNT + LOCATION_VALID_TYPE_SIZE - 1) / LOCATION_VALID_TYPE_SIZE;

/// Architectural virtual register identifier (`VMReg`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct VMReg(pub u16);

impl VMReg {
    pub const INVALID: Self = Self(u16::MAX);

    #[inline]
    pub const fn new(id: u16) -> Self {
        Self(id)
    }

    #[inline]
    pub const fn value(self) -> usize {
        self.0 as usize
    }

    #[inline]
    pub const fn is_valid(self) -> bool {
        (self.0 as usize) < REG_COUNT
    }

    #[inline]
    pub const fn next(self) -> Self {
        Self(self.0.saturating_add(1))
    }
}

/// Whether `RegisterMap` should track callee-saved register spill locations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateMap {
    Skip,
    Include,
}

/// Whether stack walking should trigger stack watermark frame processing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessFrames {
    Skip,
    Include,
}

/// Whether stack walking should continue across Project Loom continuation boundaries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WalkContinuation {
    Skip,
    Include,
}

/// HotSpot `RegisterMap` — passed to `frame::sender` during stack walks.
#[derive(Debug, Clone)]
pub struct RegisterMap {
    /// Stack address where each callee-saved register was spilled (0 = unknown).
    location: [usize; REG_COUNT],
    /// Bitset marking which entries in `location` are valid.
    location_valid: [u64; LOCATION_VALID_SIZE],
    /// Whether outgoing argument oops should be included by the caller frame.
    include_argument_oops: bool,
    /// Owning Java thread id (0 if walking an unmounted continuation).
    thread_id: u64,
    /// Current continuation stack chunk if walking a frozen/mounted chunk.
    chunk: Option<StackChunkOop>,
    /// Incremented whenever a new continuation chunk is attached.
    chunk_index: i32,
    /// Whether to update register locations on frame step.
    update_map: bool,
    /// Whether frames should be processed by stack watermark barriers.
    process_frames: bool,
    /// Whether to walk continuation frames.
    walk_cont: bool,
    /// Ignore missing register locations (diagnostic/async sampling).
    skip_missing: bool,
    /// True when walking asynchronously (e.g. AsyncGetCallTrace / JFR).
    is_async: bool,
    /// Debug guard: last frame id for which the map was updated.
    update_for_id: usize,
}

impl RegisterMap {
    /// Creates a new `RegisterMap` for a `JavaThread`.
    pub fn new(
        thread_id: u64,
        update_map: UpdateMap,
        process_frames: ProcessFrames,
        walk_cont: WalkContinuation,
    ) -> Self {
        Self {
            location: [0; REG_COUNT],
            location_valid: [0; LOCATION_VALID_SIZE],
            include_argument_oops: false,
            thread_id,
            chunk: None,
            chunk_index: 0,
            update_map: update_map == UpdateMap::Include,
            process_frames: process_frames == ProcessFrames::Include,
            walk_cont: walk_cont == WalkContinuation::Include,
            skip_missing: false,
            is_async: false,
            update_for_id: 0,
        }
    }

    /// Creates a `RegisterMap` for walking an unmounted continuation chunk.
    pub fn for_continuation(chunk: StackChunkOop, update_map: UpdateMap) -> Self {
        let mut map = Self::new(
            0,
            update_map,
            ProcessFrames::Skip,
            WalkContinuation::Include,
        );
        map.chunk = Some(chunk);
        map.chunk_index = 1;
        map
    }

    /// Clears all valid register location bits and resets `include_argument_oops`.
    pub fn clear(&mut self) {
        self.location_valid = [0; LOCATION_VALID_SIZE];
        self.include_argument_oops = false;
        self.update_for_id = 0;
    }

    /// Sets the spill address for `reg`.
    pub fn set_location(&mut self, reg: VMReg, loc: usize) {
        let v = reg.value();
        if v >= REG_COUNT {
            return;
        }
        let word = v / LOCATION_VALID_TYPE_SIZE;
        let bit = v % LOCATION_VALID_TYPE_SIZE;
        self.location[v] = loc;
        self.location_valid[word] |= 1u64 << bit;
    }

    /// Clears a single register's validity bit.
    pub fn clear_location(&mut self, reg: VMReg) {
        let v = reg.value();
        if v >= REG_COUNT {
            return;
        }
        let word = v / LOCATION_VALID_TYPE_SIZE;
        let bit = v % LOCATION_VALID_TYPE_SIZE;
        self.location[v] = 0;
        self.location_valid[word] &= !(1u64 << bit);
    }

    /// Returns the spill address for `reg` if recorded, or `None`.
    pub fn location(&self, reg: VMReg) -> Option<usize> {
        let v = reg.value();
        if v >= REG_COUNT {
            return None;
        }
        let word = v / LOCATION_VALID_TYPE_SIZE;
        let bit = v % LOCATION_VALID_TYPE_SIZE;
        if (self.location_valid[word] & (1u64 << bit)) != 0 {
            Some(self.location[v])
        } else {
            None
        }
    }

    /// Shifts all recorded register locations by `delta` bytes (used when
    /// copying/relocating a frame between carrier stack and `StackChunkOop`).
    pub fn shift_individual_registers(&mut self, delta: isize) {
        for (word_idx, &bits) in self.location_valid.iter().enumerate() {
            let mut mask = bits;
            while mask != 0 {
                let bit = mask.trailing_zeros() as usize;
                let reg_idx = word_idx * LOCATION_VALID_TYPE_SIZE + bit;
                if reg_idx < REG_COUNT {
                    self.location[reg_idx] =
                        self.location[reg_idx].wrapping_add_signed(delta);
                }
                mask &= mask - 1;
            }
        }
    }

    /// Returns the number of currently valid register locations.
    pub fn valid_count(&self) -> usize {
        self.location_valid
            .iter()
            .map(|w| w.count_ones() as usize)
            .sum()
    }

    #[inline]
    pub fn include_argument_oops(&self) -> bool {
        self.include_argument_oops
    }

    #[inline]
    pub fn set_include_argument_oops(&mut self, f: bool) {
        self.include_argument_oops = f;
    }

    #[inline]
    pub fn update_map(&self) -> bool {
        self.update_map
    }

    #[inline]
    pub fn process_frames(&self) -> bool {
        self.process_frames
    }

    #[inline]
    pub fn walk_cont(&self) -> bool {
        self.walk_cont
    }

    #[inline]
    pub fn thread_id(&self) -> u64 {
        self.thread_id
    }

    #[inline]
    pub fn in_cont(&self) -> bool {
        self.chunk.is_some()
    }

    #[inline]
    pub fn stack_chunk(&self) -> Option<&StackChunkOop> {
        self.chunk.as_ref()
    }

    pub fn set_stack_chunk(&mut self, chunk: Option<StackChunkOop>) {
        self.chunk = chunk;
        self.chunk_index += 1;
    }

    #[inline]
    pub fn chunk_index(&self) -> i32 {
        self.chunk_index
    }

    #[inline]
    pub fn skip_missing(&self) -> bool {
        self.skip_missing
    }

    #[inline]
    pub fn set_skip_missing(&mut self, skip: bool) {
        self.skip_missing = skip;
    }

    #[inline]
    pub fn is_async(&self) -> bool {
        self.is_async
    }

    #[inline]
    pub fn set_async(&mut self, is_async: bool) {
        self.is_async = is_async;
    }

    #[inline]
    pub fn update_for_id(&self) -> usize {
        self.update_for_id
    }

    #[inline]
    pub fn set_update_for_id(&mut self, id: usize) {
        self.update_for_id = id;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_register_map_set_clear_shift() {
        let mut map = RegisterMap::new(
            7,
            UpdateMap::Include,
            ProcessFrames::Include,
            WalkContinuation::Skip,
        );
        let rbx = VMReg::new(3);
        let r12 = VMReg::new(72);

        assert_eq!(map.location(rbx), None);
        map.set_location(rbx, 0x1000);
        map.set_location(r12, 0x1040);
        assert_eq!(map.valid_count(), 2);
        assert_eq!(map.location(rbx), Some(0x1000));
        assert_eq!(map.location(r12), Some(0x1040));

        map.shift_individual_registers(0x100);
        assert_eq!(map.location(rbx), Some(0x1100));
        assert_eq!(map.location(r12), Some(0x1140));

        map.clear_location(rbx);
        assert_eq!(map.location(rbx), None);
        assert_eq!(map.valid_count(), 1);

        map.clear();
        assert_eq!(map.valid_count(), 0);
    }

    #[test]
    fn test_register_map_continuation() {
        let chunk = StackChunkOop::new(256);
        let mut map = RegisterMap::for_continuation(chunk, UpdateMap::Skip);
        assert!(map.in_cont());
        assert!(map.walk_cont());
        assert!(!map.update_map());
        assert_eq!(map.chunk_index(), 1);
        map.set_stack_chunk(None);
        assert!(!map.in_cont());
        assert_eq!(map.chunk_index(), 2);
    }
}
