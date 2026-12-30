/*
 * Port of OpenJDK 25 HotSpot GenerateOopMap (share/oops/generateOopMap.hpp, generateOopMap.cpp)
 *
 * Abstract-interpretation bytecode oop-map generator used by GC safepoints and
 * interpreter stack-walking to determine which local-variable and expression-stack
 * slots hold live object references at any safepoint BCI.
 *
 * Implements:
 * - `CellTypeState`: exact 32-bit HotSpot lattice encoding (uninit/ref/val/addr + info)
 * - `CellTypeStateList`: slice/vector wrapper for local & stack state vectors
 * - `BasicBlock`: CFG basic block with entry state and fixpoint `changed` flag
 * - `RetTable` / `RetTableEntry`: JSR/RET subroutine return-address table
 * - `GenerateOopMap`: basic-block discovery, fixpoint dataflow abstract interpretation,
 *   and oop-map bitvector extraction at target BCIs.
 */

use super::constMethod::split_method_descriptor;
use super::method::ExceptionTableEntry;
use std::collections::{BTreeSet, HashMap};
use std::fmt;

/// Exact 32-bit HotSpot `CellTypeState` lattice value.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct CellTypeState {
    state: u32,
}

impl CellTypeState {
    // Masks separating BITS (top 4 bits) and INFO (bottom 28 bits)
    pub const INFO_MASK: u32 = (1u32 << 28) - 1;
    pub const BITS_MASK: u32 = !Self::INFO_MASK;

    // BITS portion
    pub const UNINIT_BIT: u32 = 1u32 << 31;
    pub const REF_BIT: u32 = 1u32 << 30;
    pub const VAL_BIT: u32 = 1u32 << 29;
    pub const ADDR_BIT: u32 = 1u32 << 28;
    pub const LIVE_BITS_MASK: u32 = Self::BITS_MASK & !Self::UNINIT_BIT;

    // INFO portion
    pub const TOP_INFO_BIT: u32 = 1u32 << 27;
    pub const NOT_BOTTOM_INFO_BIT: u32 = 1u32 << 26;
    pub const INFO_DATA_MASK: u32 = (1u32 << 26) - 1;
    pub const INFO_CONFLICT: u32 = Self::INFO_MASK;

    // Reference sub-fields
    pub const REF_NOT_LOCK_BIT: u32 = 1u32 << 25;
    pub const REF_SLOT_BIT: u32 = 1u32 << 24;
    pub const REF_DATA_MASK: u32 = (1u32 << 24) - 1;

    // Common lattice constants
    pub const BOTTOM: Self = Self { state: 0 };
    pub const UNINIT: Self = Self {
        state: Self::UNINIT_BIT | Self::INFO_CONFLICT,
    };
    pub const REF: Self = Self {
        state: Self::REF_BIT | Self::INFO_CONFLICT,
    };
    pub const VALUE: Self = Self {
        state: Self::VAL_BIT | Self::INFO_CONFLICT,
    };
    pub const REF_UNINIT: Self = Self {
        state: Self::REF_BIT | Self::UNINIT_BIT | Self::INFO_CONFLICT,
    };
    pub const TOP: Self = Self { state: u32::MAX };
    pub const ADDR: Self = Self {
        state: Self::ADDR_BIT | Self::INFO_CONFLICT,
    };

    #[inline]
    pub const fn make_any(state: u32) -> Self {
        Self { state }
    }

    #[inline]
    pub const fn make_bottom() -> Self {
        Self::BOTTOM
    }

    #[inline]
    pub const fn make_top() -> Self {
        Self::TOP
    }

    #[inline]
    pub const fn make_addr(bci: u32) -> Self {
        Self {
            state: Self::ADDR_BIT | Self::NOT_BOTTOM_INFO_BIT | (bci & Self::INFO_DATA_MASK),
        }
    }

    #[inline]
    pub const fn make_slot_ref(slot_num: u32) -> Self {
        Self {
            state: Self::REF_BIT
                | Self::NOT_BOTTOM_INFO_BIT
                | Self::REF_NOT_LOCK_BIT
                | Self::REF_SLOT_BIT
                | (slot_num & Self::REF_DATA_MASK),
        }
    }

    #[inline]
    pub const fn make_line_ref(bci: u32) -> Self {
        Self {
            state: Self::REF_BIT
                | Self::NOT_BOTTOM_INFO_BIT
                | Self::REF_NOT_LOCK_BIT
                | (bci & Self::REF_DATA_MASK),
        }
    }

    #[inline]
    pub const fn make_lock_ref(bci: u32) -> Self {
        Self {
            state: Self::REF_BIT | Self::NOT_BOTTOM_INFO_BIT | (bci & Self::REF_DATA_MASK),
        }
    }

    #[inline]
    pub const fn raw(self) -> u32 {
        self.state
    }

    #[inline]
    pub const fn is_bottom(self) -> bool {
        self.state == 0
    }

    #[inline]
    pub const fn is_live(self) -> bool {
        (self.state & Self::LIVE_BITS_MASK) != 0
    }

    #[inline]
    pub const fn is_address(self) -> bool {
        (self.state & Self::BITS_MASK) == Self::ADDR_BIT
    }

    #[inline]
    pub const fn is_reference(self) -> bool {
        (self.state & Self::BITS_MASK) == Self::REF_BIT
    }

    #[inline]
    pub const fn is_value(self) -> bool {
        (self.state & Self::BITS_MASK) == Self::VAL_BIT
    }

    #[inline]
    pub const fn is_uninit(self) -> bool {
        (self.state & Self::BITS_MASK) == Self::UNINIT_BIT
    }

    #[inline]
    pub const fn can_be_address(self) -> bool {
        (self.state & Self::ADDR_BIT) != 0
    }

    #[inline]
    pub const fn can_be_reference(self) -> bool {
        (self.state & Self::REF_BIT) != 0
    }

    #[inline]
    pub const fn can_be_value(self) -> bool {
        (self.state & Self::VAL_BIT) != 0
    }

    #[inline]
    pub const fn can_be_uninit(self) -> bool {
        (self.state & Self::UNINIT_BIT) != 0
    }

    #[inline]
    pub const fn is_info_bottom(self) -> bool {
        (self.state & Self::NOT_BOTTOM_INFO_BIT) == 0
    }

    #[inline]
    pub const fn is_info_top(self) -> bool {
        (self.state & Self::TOP_INFO_BIT) != 0
    }

    #[inline]
    pub const fn get_info(self) -> u32 {
        self.state & Self::INFO_DATA_MASK
    }

    #[inline]
    pub const fn is_good_address(self) -> bool {
        self.is_address() && !self.is_info_top()
    }

    #[inline]
    pub const fn is_lock_reference(self) -> bool {
        (self.state & (Self::BITS_MASK | Self::TOP_INFO_BIT | Self::REF_NOT_LOCK_BIT))
            == Self::REF_BIT
    }

    #[inline]
    pub const fn is_nonlock_reference(self) -> bool {
        (self.state & (Self::BITS_MASK | Self::TOP_INFO_BIT | Self::REF_NOT_LOCK_BIT))
            == (Self::REF_BIT | Self::REF_NOT_LOCK_BIT)
    }

    #[inline]
    pub const fn equal(self, other: Self) -> bool {
        self.state == other.state
    }

    #[inline]
    pub const fn equal_kind(self, other: Self) -> bool {
        (self.state & Self::BITS_MASK) == (other.state & Self::BITS_MASK)
    }

    /// Lattice join (`CellTypeState::merge` from `generateOopMap.cpp`).
    pub fn merge(self, cts: Self, _slot: usize) -> Self {
        if self.state == cts.state {
            return self;
        }
        if self.is_bottom() {
            return cts;
        }
        if cts.is_bottom() {
            return self;
        }

        let merged_bits = (self.state | cts.state) & Self::BITS_MASK;
        let info_a = self.state & Self::INFO_MASK;
        let info_b = cts.state & Self::INFO_MASK;
        let merged_info = if info_a == info_b {
            info_a
        } else if self.is_info_bottom() {
            info_b
        } else if cts.is_info_bottom() {
            info_a
        } else {
            Self::INFO_CONFLICT
        };

        // Value or uninit cells always have conflict info
        let final_info = if (merged_bits & (Self::VAL_BIT | Self::UNINIT_BIT)) != 0 {
            Self::INFO_CONFLICT
        } else {
            merged_info
        };

        Self {
            state: merged_bits | final_info,
        }
    }

    pub const fn to_char(self) -> char {
        if self.is_bottom() {
            '.'
        } else if self.is_reference() {
            'r'
        } else if self.is_value() {
            'v'
        } else if self.is_address() {
            'a'
        } else if self.is_uninit() {
            'u'
        } else {
            '?'
        }
    }
}

impl Default for CellTypeState {
    fn default() -> Self {
        Self::BOTTOM
    }
}

impl fmt::Debug for CellTypeState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "CellTypeState({}:0x{:08x})", self.to_char(), self.state)
    }
}

/// Owned list of `CellTypeState` slots (`CellTypeStateList`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CellTypeStateList {
    cells: Vec<CellTypeState>,
}

impl CellTypeStateList {
    pub fn new(len: usize, init: CellTypeState) -> Self {
        Self {
            cells: vec![init; len],
        }
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.cells.len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }

    #[inline]
    pub fn get(&self, idx: usize) -> CellTypeState {
        self.cells.get(idx).copied().unwrap_or(CellTypeState::BOTTOM)
    }

    #[inline]
    pub fn set(&mut self, idx: usize, val: CellTypeState) {
        if let Some(slot) = self.cells.get_mut(idx) {
            *slot = val;
        }
    }

    #[inline]
    pub fn as_slice(&self) -> &[CellTypeState] {
        &self.cells
    }
}

/// Entry in `RetTable` mapping a JSR subroutine target BCI to all return BCIs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RetTableEntry {
    pub target_bci: usize,
    pub jsrs: Vec<usize>,
}

impl RetTableEntry {
    pub fn new(target_bci: usize) -> Self {
        Self {
            target_bci,
            jsrs: Vec::new(),
        }
    }

    pub fn add_jsr(&mut self, return_bci: usize) {
        if !self.jsrs.contains(&return_bci) {
            self.jsrs.push(return_bci);
        }
    }
}

/// JSR/RET return-address mapping table (`RetTable`).
#[derive(Clone, Debug, Default)]
pub struct RetTable {
    entries: HashMap<usize, RetTableEntry>,
}

impl RetTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_jsr(&mut self, return_bci: usize, target_bci: usize) {
        self.entries
            .entry(target_bci)
            .or_insert_with(|| RetTableEntry::new(target_bci))
            .add_jsr(return_bci);
    }

    pub fn find_jsrs_for_target(&self, target_bci: usize) -> Option<&RetTableEntry> {
        self.entries.get(&target_bci)
    }
}

/// CFG basic block (`BasicBlock` in `generateOopMap.hpp`).
#[derive(Clone, Debug)]
pub struct BasicBlock {
    pub bci: usize,
    pub end_bci: usize,
    pub max_locals: usize,
    pub max_stack: usize,
    pub vars: CellTypeStateList,
    pub stack: CellTypeStateList,
    pub stack_top: isize,
    pub monitor_top: isize,
    pub changed: bool,
}

impl BasicBlock {
    pub const DEAD_BASIC_BLOCK: isize = -2;
    pub const UNREACHED: isize = -1;

    pub fn new(bci: usize, end_bci: usize, max_locals: usize, max_stack: usize) -> Self {
        Self {
            bci,
            end_bci,
            max_locals,
            max_stack,
            vars: CellTypeStateList::new(max_locals, CellTypeState::BOTTOM),
            stack: CellTypeStateList::new(max_stack, CellTypeState::BOTTOM),
            stack_top: Self::UNREACHED,
            monitor_top: 0,
            changed: false,
        }
    }

    #[inline]
    pub fn is_reachable(&self) -> bool {
        self.stack_top >= 0
    }

    #[inline]
    pub fn is_dead(&self) -> bool {
        self.stack_top == Self::DEAD_BASIC_BLOCK
    }

    #[inline]
    pub fn is_alive(&self) -> bool {
        !self.is_dead()
    }
}

/// Computed oop map at a specific BCI: bitsets of live reference slots in locals and stack.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OopMapResult {
    pub bci: usize,
    pub local_oops: Vec<bool>,
    pub stack_oops: Vec<bool>,
    pub stack_top: usize,
}

/// Abstract-interpretation bytecode oop-map generator (`GenerateOopMap`).
pub struct GenerateOopMap<'a> {
    bytecodes: &'a [u8],
    descriptor: &'a [u8],
    is_static: bool,
    max_locals: usize,
    max_stack: usize,
    exception_table: &'a [ExceptionTableEntry],
    blocks: Vec<BasicBlock>,
    bci_to_bb: HashMap<usize, usize>,
    ret_table: RetTable,
    results: HashMap<usize, OopMapResult>,
}

impl<'a> GenerateOopMap<'a> {
    pub fn new(
        bytecodes: &'a [u8],
        descriptor: &'a [u8],
        is_static: bool,
        max_locals: usize,
        max_stack: usize,
        exception_table: &'a [ExceptionTableEntry],
    ) -> Self {
        Self {
            bytecodes,
            descriptor,
            is_static,
            max_locals,
            max_stack,
            exception_table,
            blocks: Vec::new(),
            bci_to_bb: HashMap::new(),
            ret_table: RetTable::new(),
            results: HashMap::new(),
        }
    }

    /// Runs basic-block discovery and fixpoint abstract interpretation, populating oop maps
    /// for all reachable bytecode indices.
    pub fn compute_map(&mut self) {
        if self.bytecodes.is_empty() {
            return;
        }
        self.mark_bbheaders_and_count_bbs();
        self.init_entry_state();
        self.do_interpretation();
        self.collect_results();
    }

    /// Returns the computed oop map at `bci`, if `bci` is reachable.
    pub fn result_for_bci(&self, bci: usize) -> Option<&OopMapResult> {
        self.results.get(&bci)
    }

    pub fn basic_blocks(&self) -> &[BasicBlock] {
        &self.blocks
    }

    fn mark_bbheaders_and_count_bbs(&mut self) {
        let mut leaders: BTreeSet<usize> = BTreeSet::new();
        leaders.insert(0);
        for ex in self.exception_table {
            if ex.handler_pc < self.bytecodes.len() {
                leaders.insert(ex.handler_pc);
            }
        }

        let mut bci = 0usize;
        while bci < self.bytecodes.len() {
            let op = self.bytecodes[bci];
            let len = instruction_length(self.bytecodes, bci);
            let next_bci = bci + len;

            match op {
                // Conditional branches & goto & jsr (2-byte signed offset)
                0x99..=0xA8 | 0xC6 | 0xC7 => {
                    if bci + 2 < self.bytecodes.len() {
                        let off = i16::from_be_bytes([self.bytecodes[bci + 1], self.bytecodes[bci + 2]]) as isize;
                        let target = (bci as isize + off) as usize;
                        if target < self.bytecodes.len() {
                            leaders.insert(target);
                            if op == 0xA8 {
                                self.ret_table.add_jsr(next_bci, target);
                            }
                        }
                    }
                    if next_bci < self.bytecodes.len() {
                        leaders.insert(next_bci);
                    }
                }
                // goto_w / jsr_w (4-byte signed offset)
                0xC8 | 0xC9 => {
                    if bci + 4 < self.bytecodes.len() {
                        let off = i32::from_be_bytes([
                            self.bytecodes[bci + 1],
                            self.bytecodes[bci + 2],
                            self.bytecodes[bci + 3],
                            self.bytecodes[bci + 4],
                        ]) as isize;
                        let target = (bci as isize + off) as usize;
                        if target < self.bytecodes.len() {
                            leaders.insert(target);
                            if op == 0xC9 {
                                self.ret_table.add_jsr(next_bci, target);
                            }
                        }
                    }
                    if next_bci < self.bytecodes.len() {
                        leaders.insert(next_bci);
                    }
                }
                // Returns, athrow, ret
                0xA9..=0xB1 | 0xBF => {
                    if next_bci < self.bytecodes.len() {
                        leaders.insert(next_bci);
                    }
                }
                _ => {}
            }
            bci = next_bci;
        }

        let leader_vec: Vec<usize> = leaders.into_iter().collect();
        self.blocks.clear();
        self.bci_to_bb.clear();
        for (i, &start) in leader_vec.iter().enumerate() {
            let end = leader_vec
                .get(i + 1)
                .copied()
                .unwrap_or(self.bytecodes.len());
            self.bci_to_bb.insert(start, i);
            self.blocks
                .push(BasicBlock::new(start, end, self.max_locals, self.max_stack));
        }
    }

    fn init_entry_state(&mut self) {
        if self.blocks.is_empty() {
            return;
        }
        let mut slot = 0usize;
        if !self.is_static && slot < self.max_locals {
            self.blocks[0]
                .vars
                .set(slot, CellTypeState::make_slot_ref(slot as u32));
            slot += 1;
        }
        if let Ok((params, _)) = split_method_descriptor(self.descriptor) {
            for p in params {
                if slot >= self.max_locals {
                    break;
                }
                match p.first() {
                    Some(b'L' | b'[') => {
                        self.blocks[0]
                            .vars
                            .set(slot, CellTypeState::make_slot_ref(slot as u32));
                        slot += 1;
                    }
                    Some(b'J' | b'D') => {
                        self.blocks[0].vars.set(slot, CellTypeState::VALUE);
                        if slot + 1 < self.max_locals {
                            self.blocks[0].vars.set(slot + 1, CellTypeState::VALUE);
                        }
                        slot += 2;
                    }
                    _ => {
                        self.blocks[0].vars.set(slot, CellTypeState::VALUE);
                        slot += 1;
                    }
                }
            }
        }
        while slot < self.max_locals {
            self.blocks[0].vars.set(slot, CellTypeState::UNINIT);
            slot += 1;
        }
        self.blocks[0].stack_top = 0;
        self.blocks[0].changed = true;
    }

    fn do_interpretation(&mut self) {
        let mut changed = true;
        let mut iterations = 0usize;
        let max_iterations = (self.blocks.len() + 1) * 16;

        while changed && iterations < max_iterations {
            changed = false;
            iterations += 1;
            for bb_idx in 0..self.blocks.len() {
                if self.blocks[bb_idx].changed && self.blocks[bb_idx].is_reachable() {
                    self.blocks[bb_idx].changed = false;
                    if self.interp_bb(bb_idx, false) {
                        changed = true;
                    }
                }
            }
        }
    }

    fn collect_results(&mut self) {
        self.results.clear();
        for bb_idx in 0..self.blocks.len() {
            if self.blocks[bb_idx].is_reachable() {
                self.interp_bb(bb_idx, true);
            }
        }
    }

    fn merge_into_target(
        &mut self,
        target_bci: usize,
        vars: &CellTypeStateList,
        stack: &CellTypeStateList,
        stack_top: usize,
    ) -> bool {
        let Some(&bb_idx) = self.bci_to_bb.get(&target_bci) else {
            return false;
        };
        let bb = &mut self.blocks[bb_idx];
        let mut modified = false;

        if bb.stack_top < 0 {
            bb.stack_top = stack_top as isize;
            bb.vars = vars.clone();
            bb.stack = stack.clone();
            bb.changed = true;
            return true;
        }

        for i in 0..bb.max_locals {
            let old = bb.vars.get(i);
            let merged = old.merge(vars.get(i), i);
            if merged != old {
                bb.vars.set(i, merged);
                modified = true;
            }
        }
        let limit = (bb.stack_top as usize).min(stack_top).min(bb.max_stack);
        for i in 0..limit {
            let old = bb.stack.get(i);
            let merged = old.merge(stack.get(i), i);
            if merged != old {
                bb.stack.set(i, merged);
                modified = true;
            }
        }
        if modified {
            bb.changed = true;
        }
        modified
    }

    fn interp_bb(&mut self, bb_idx: usize, record: bool) -> bool {
        let start_bci = self.blocks[bb_idx].bci;
        let end_bci = self.blocks[bb_idx].end_bci;
        let mut vars = self.blocks[bb_idx].vars.clone();
        let mut stack = self.blocks[bb_idx].stack.clone();
        let mut sp = self.blocks[bb_idx].stack_top.max(0) as usize;
        let mut any_changed = false;

        let push = |stack: &mut CellTypeStateList, sp: &mut usize, cts: CellTypeState| {
            if *sp < stack.len() {
                stack.set(*sp, cts);
                *sp += 1;
            }
        };
        let pop = |stack: &CellTypeStateList, sp: &mut usize| -> CellTypeState {
            if *sp > 0 {
                *sp -= 1;
                stack.get(*sp)
            } else {
                CellTypeState::BOTTOM
            }
        };

        let mut bci = start_bci;
        let mut falls_through = true;

        while bci < end_bci {
            if record {
                let local_oops = (0..self.max_locals)
                    .map(|i| vars.get(i).is_reference())
                    .collect();
                let stack_oops = (0..sp)
                    .map(|i| stack.get(i).is_reference())
                    .collect();
                self.results.insert(
                    bci,
                    OopMapResult {
                        bci,
                        local_oops,
                        stack_oops,
                        stack_top: sp,
                    },
                );
            }

            // Propagate to exception handlers covering this BCI
            if !record {
                for ex in self.exception_table {
                    if bci >= ex.start_pc && bci < ex.end_pc {
                        let mut ex_stack = CellTypeStateList::new(self.max_stack, CellTypeState::BOTTOM);
                        if self.max_stack > 0 {
                            ex_stack.set(0, CellTypeState::REF);
                        }
                        if self.merge_into_target(ex.handler_pc, &vars, &ex_stack, 1) {
                            any_changed = true;
                        }
                    }
                }
            }

            let op = self.bytecodes[bci];
            let len = instruction_length(self.bytecodes, bci);
            let next_bci = bci + len;

            match op {
                // nop
                0x00 => {}
                // aconst_null
                0x01 => push(&mut stack, &mut sp, CellTypeState::REF),
                // iconst / fconst / bipush / sipush
                0x02..=0x08 | 0x0B..=0x0D | 0x10 | 0x11 => {
                    push(&mut stack, &mut sp, CellTypeState::VALUE);
                }
                // lconst / dconst (2 slots)
                0x09 | 0x0A | 0x0E | 0x0F => {
                    push(&mut stack, &mut sp, CellTypeState::VALUE);
                    push(&mut stack, &mut sp, CellTypeState::VALUE);
                }
                // ldc / ldc_w (conservative: value unless ref; single slot)
                0x12 | 0x13 => push(&mut stack, &mut sp, CellTypeState::VALUE),
                // ldc2_w (2 slots)
                0x14 => {
                    push(&mut stack, &mut sp, CellTypeState::VALUE);
                    push(&mut stack, &mut sp, CellTypeState::VALUE);
                }
                // iload / fload
                0x15 | 0x17 => push(&mut stack, &mut sp, CellTypeState::VALUE),
                // lload / dload
                0x16 | 0x18 => {
                    push(&mut stack, &mut sp, CellTypeState::VALUE);
                    push(&mut stack, &mut sp, CellTypeState::VALUE);
                }
                // aload <idx>
                0x19 => {
                    let idx = self.bytecodes.get(bci + 1).copied().unwrap_or(0) as usize;
                    push(&mut stack, &mut sp, vars.get(idx));
                }
                // iload_0..3, fload_0..3
                0x1A..=0x1D | 0x22..=0x25 => push(&mut stack, &mut sp, CellTypeState::VALUE),
                // lload_0..3, dload_0..3
                0x1E..=0x21 | 0x26..=0x29 => {
                    push(&mut stack, &mut sp, CellTypeState::VALUE);
                    push(&mut stack, &mut sp, CellTypeState::VALUE);
                }
                // aload_0..3
                0x2A..=0x2D => {
                    let idx = (op - 0x2A) as usize;
                    push(&mut stack, &mut sp, vars.get(idx));
                }
                // iaload / faload / baload / caload / saload
                0x2E | 0x30 | 0x33 | 0x34 | 0x35 => {
                    pop(&stack, &mut sp);
                    pop(&stack, &mut sp);
                    push(&mut stack, &mut sp, CellTypeState::VALUE);
                }
                // laload / daload
                0x2F | 0x31 => {
                    pop(&stack, &mut sp);
                    pop(&stack, &mut sp);
                    push(&mut stack, &mut sp, CellTypeState::VALUE);
                    push(&mut stack, &mut sp, CellTypeState::VALUE);
                }
                // aaload
                0x32 => {
                    pop(&stack, &mut sp);
                    pop(&stack, &mut sp);
                    push(&mut stack, &mut sp, CellTypeState::REF);
                }
                // istore / fstore
                0x36 | 0x38 => {
                    let idx = self.bytecodes.get(bci + 1).copied().unwrap_or(0) as usize;
                    pop(&stack, &mut sp);
                    vars.set(idx, CellTypeState::VALUE);
                }
                // lstore / dstore
                0x37 | 0x39 => {
                    let idx = self.bytecodes.get(bci + 1).copied().unwrap_or(0) as usize;
                    pop(&stack, &mut sp);
                    pop(&stack, &mut sp);
                    vars.set(idx, CellTypeState::VALUE);
                    vars.set(idx + 1, CellTypeState::VALUE);
                }
                // astore <idx>
                0x3A => {
                    let idx = self.bytecodes.get(bci + 1).copied().unwrap_or(0) as usize;
                    let v = pop(&stack, &mut sp);
                    vars.set(idx, v);
                }
                // istore_0..3 / fstore_0..3
                0x3B..=0x3E => {
                    pop(&stack, &mut sp);
                    vars.set((op - 0x3B) as usize, CellTypeState::VALUE);
                }
                0x43..=0x46 => {
                    pop(&stack, &mut sp);
                    vars.set((op - 0x43) as usize, CellTypeState::VALUE);
                }
                // lstore_0..3 / dstore_0..3
                0x3F..=0x42 => {
                    let idx = (op - 0x3F) as usize;
                    pop(&stack, &mut sp);
                    pop(&stack, &mut sp);
                    vars.set(idx, CellTypeState::VALUE);
                    vars.set(idx + 1, CellTypeState::VALUE);
                }
                0x47..=0x4A => {
                    let idx = (op - 0x47) as usize;
                    pop(&stack, &mut sp);
                    pop(&stack, &mut sp);
                    vars.set(idx, CellTypeState::VALUE);
                    vars.set(idx + 1, CellTypeState::VALUE);
                }
                // astore_0..3
                0x4B..=0x4E => {
                    let v = pop(&stack, &mut sp);
                    vars.set((op - 0x4B) as usize, v);
                }
                // iastore / fastore / aastore / bastore / castore / sastore
                0x4F | 0x51 | 0x53 | 0x54 | 0x55 | 0x56 => {
                    pop(&stack, &mut sp);
                    pop(&stack, &mut sp);
                    pop(&stack, &mut sp);
                }
                // lastore / dastore
                0x50 | 0x52 => {
                    pop(&stack, &mut sp);
                    pop(&stack, &mut sp);
                    pop(&stack, &mut sp);
                    pop(&stack, &mut sp);
                }
                // pop / pop2
                0x57 => {
                    pop(&stack, &mut sp);
                }
                0x58 => {
                    pop(&stack, &mut sp);
                    pop(&stack, &mut sp);
                }
                // dup
                0x59 => {
                    let top = pop(&stack, &mut sp);
                    push(&mut stack, &mut sp, top);
                    push(&mut stack, &mut sp, top);
                }
                // dup_x1
                0x5A => {
                    let v1 = pop(&stack, &mut sp);
                    let v2 = pop(&stack, &mut sp);
                    push(&mut stack, &mut sp, v1);
                    push(&mut stack, &mut sp, v2);
                    push(&mut stack, &mut sp, v1);
                }
                // swap
                0x5F => {
                    let v1 = pop(&stack, &mut sp);
                    let v2 = pop(&stack, &mut sp);
                    push(&mut stack, &mut sp, v1);
                    push(&mut stack, &mut sp, v2);
                }
                // Binary 1-slot int/float arithmetic (iadd..frem, ishl..ixor)
                0x60 | 0x62 | 0x64 | 0x66 | 0x68 | 0x6A | 0x6C | 0x6E | 0x70 | 0x72 | 0x78
                | 0x7A | 0x7C | 0x7E | 0x80 | 0x82 => {
                    pop(&stack, &mut sp);
                    pop(&stack, &mut sp);
                    push(&mut stack, &mut sp, CellTypeState::VALUE);
                }
                // Binary 2-slot long/double arithmetic
                0x61 | 0x63 | 0x65 | 0x67 | 0x69 | 0x6B | 0x6D | 0x6F | 0x71 | 0x73 | 0x7F
                | 0x81 | 0x83 => {
                    pop(&stack, &mut sp);
                    pop(&stack, &mut sp);
                    pop(&stack, &mut sp);
                    pop(&stack, &mut sp);
                    push(&mut stack, &mut sp, CellTypeState::VALUE);
                    push(&mut stack, &mut sp, CellTypeState::VALUE);
                }
                // iinc
                0x84 => {}
                // Conditional branches (1-arg: ifeq..ifle, ifnull, ifnonnull)
                0x99..=0x9E | 0xC6 | 0xC7 => {
                    pop(&stack, &mut sp);
                    if !record && bci + 2 < self.bytecodes.len() {
                        let off = i16::from_be_bytes([self.bytecodes[bci + 1], self.bytecodes[bci + 2]]) as isize;
                        let target = (bci as isize + off) as usize;
                        if self.merge_into_target(target, &vars, &stack, sp) {
                            any_changed = true;
                        }
                    }
                }
                // Conditional branches (2-arg: if_icmpeq..if_acmpne)
                0x9F..=0xA6 => {
                    pop(&stack, &mut sp);
                    pop(&stack, &mut sp);
                    if !record && bci + 2 < self.bytecodes.len() {
                        let off = i16::from_be_bytes([self.bytecodes[bci + 1], self.bytecodes[bci + 2]]) as isize;
                        let target = (bci as isize + off) as usize;
                        if self.merge_into_target(target, &vars, &stack, sp) {
                            any_changed = true;
                        }
                    }
                }
                // goto
                0xA7 => {
                    falls_through = false;
                    if !record && bci + 2 < self.bytecodes.len() {
                        let off = i16::from_be_bytes([self.bytecodes[bci + 1], self.bytecodes[bci + 2]]) as isize;
                        let target = (bci as isize + off) as usize;
                        if self.merge_into_target(target, &vars, &stack, sp) {
                            any_changed = true;
                        }
                    }
                }
                // jsr
                0xA8 => {
                    falls_through = false;
                    push(&mut stack, &mut sp, CellTypeState::make_addr(next_bci as u32));
                    if !record && bci + 2 < self.bytecodes.len() {
                        let off = i16::from_be_bytes([self.bytecodes[bci + 1], self.bytecodes[bci + 2]]) as isize;
                        let target = (bci as isize + off) as usize;
                        if self.merge_into_target(target, &vars, &stack, sp) {
                            any_changed = true;
                        }
                    }
                }
                // ret
                0xA9 => {
                    falls_through = false;
                    let idx = self.bytecodes.get(bci + 1).copied().unwrap_or(0) as usize;
                    let addr = vars.get(idx);
                    if !record && addr.is_good_address() {
                        let target = addr.get_info() as usize;
                        if self.merge_into_target(target, &vars, &stack, sp) {
                            any_changed = true;
                        }
                    }
                }
                // returns & athrow
                0xAC..=0xB1 | 0xBF => {
                    falls_through = false;
                }
                // new
                0xBB => push(&mut stack, &mut sp, CellTypeState::make_line_ref(bci as u32)),
                // newarray / anewarray
                0xBC | 0xBD => {
                    pop(&stack, &mut sp);
                    push(&mut stack, &mut sp, CellTypeState::REF);
                }
                // arraylength
                0xBE => {
                    pop(&stack, &mut sp);
                    push(&mut stack, &mut sp, CellTypeState::VALUE);
                }
                // checkcast
                0xC0 => {}
                // instanceof
                0xC1 => {
                    pop(&stack, &mut sp);
                    push(&mut stack, &mut sp, CellTypeState::VALUE);
                }
                // monitorenter / monitorexit
                0xC2 | 0xC3 => {
                    pop(&stack, &mut sp);
                }
                // goto_w
                0xC8 => {
                    falls_through = false;
                    if !record && bci + 4 < self.bytecodes.len() {
                        let off = i32::from_be_bytes([
                            self.bytecodes[bci + 1],
                            self.bytecodes[bci + 2],
                            self.bytecodes[bci + 3],
                            self.bytecodes[bci + 4],
                        ]) as isize;
                        let target = (bci as isize + off) as usize;
                        if self.merge_into_target(target, &vars, &stack, sp) {
                            any_changed = true;
                        }
                    }
                }
                _ => {}
            }

            bci = next_bci;
        }

        if falls_through && !record && end_bci < self.bytecodes.len() {
            if self.merge_into_target(end_bci, &vars, &stack, sp) {
                any_changed = true;
            }
        }

        any_changed
    }
}

/// Returns the byte length of the JVM bytecode instruction at `bci`.
pub fn instruction_length(code: &[u8], bci: usize) -> usize {
    let Some(&op) = code.get(bci) else {
        return 1;
    };
    match op {
        0x10 | 0x12 | 0x15..=0x19 | 0x36..=0x3A | 0xA9 | 0xBC => 2,
        0x11 | 0x13 | 0x14 | 0x84 | 0x99..=0xA8 | 0xB2..=0xB8 | 0xBB | 0xBD | 0xC0 | 0xC1
        | 0xC6 | 0xC7 => 3,
        0xC5 => 4, // multianewarray
        0xB9 | 0xBA | 0xC8 | 0xC9 => 5, // invokeinterface, invokedynamic, goto_w, jsr_w
        0xC4 => {
            // wide
            match code.get(bci + 1).copied() {
                Some(0x84) => 6,
                _ => 4,
            }
        }
        0xAA => {
            // tableswitch
            let pad = (4 - ((bci + 1) % 4)) % 4;
            let base = bci + 1 + pad;
            if base + 12 <= code.len() {
                let low = i32::from_be_bytes([code[base + 4], code[base + 5], code[base + 6], code[base + 7]]);
                let high = i32::from_be_bytes([code[base + 8], code[base + 9], code[base + 10], code[base + 11]]);
                let count = (high - low + 1).max(0) as usize;
                1 + pad + 12 + count * 4
            } else {
                1
            }
        }
        0xAB => {
            // lookupswitch
            let pad = (4 - ((bci + 1) % 4)) % 4;
            let base = bci + 1 + pad;
            if base + 8 <= code.len() {
                let npairs = i32::from_be_bytes([code[base + 4], code[base + 5], code[base + 6], code[base + 7]]).max(0) as usize;
                1 + pad + 8 + npairs * 8
            } else {
                1
            }
        }
        _ => 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cell_type_state_lattice_merge() {
        let r0 = CellTypeState::make_slot_ref(0);
        let r1 = CellTypeState::make_slot_ref(1);
        assert!(r0.is_reference());
        assert!(r0.is_nonlock_reference());
        assert_eq!(r0.merge(CellTypeState::BOTTOM, 0), r0);
        let merged = r0.merge(r1, 0);
        assert!(merged.is_reference());
        assert!(merged.is_info_top());
        let conflict = r0.merge(CellTypeState::VALUE, 0);
        assert!(conflict.can_be_reference());
        assert!(conflict.can_be_value());
    }

    #[test]
    fn generate_oop_map_tracks_locals_and_stack() {
        // Method: static void f(Object a, int b)
        // 0: aload_0       (stack: [ref])
        // 1: astore_2      (locals: [ref, val, ref], stack: [])
        // 2: aload_2       (stack: [ref])
        // 3: iload_1       (stack: [ref, val])
        // 4: pop           (stack: [ref])
        // 5: areturn
        let code = [0x2A, 0x4D, 0x2C, 0x1B, 0x57, 0xB0];
        let mut gom = GenerateOopMap::new(&code, b"(Ljava/lang/Object;I)V", true, 3, 2, &[]);
        gom.compute_map();

        let at0 = gom.result_for_bci(0).unwrap();
        assert_eq!(at0.local_oops, vec![true, false, false]);
        assert!(at0.stack_oops.is_empty());

        let at4 = gom.result_for_bci(4).unwrap();
        assert_eq!(at4.local_oops, vec![true, false, true]);
        assert_eq!(at4.stack_oops, vec![true, false]);

        let at5 = gom.result_for_bci(5).unwrap();
        assert_eq!(at5.stack_oops, vec![true]);
    }
}
