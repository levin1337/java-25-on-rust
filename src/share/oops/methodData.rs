/*
 * Port of OpenJDK 25 HotSpot MethodData (share/oops/methodData.hpp, methodData.cpp)
 *
 * Implements the MethodData Object (MDO) profiling hierarchy used by the
 * interpreter, C1, and C2 compilers:
 * - `DataLayout` / `DataLayoutTag`
 * - `ProfileData` enum + typed structs:
 *   `BitData`, `CounterData`, `JumpData`, `BranchData`, `ReceiverTypeData`,
 *   `VirtualCallData`, `RetData`, `MultiBranchData`, `ArgInfoData`,
 *   `ParametersTypeData`, `SpeculativeTrapData`
 * - `CompilerCounters` (decompile/overflow/trap histogram)
 * - `MethodData` (invocation/backedge counters, escape-analysis bitsets,
 *   per-BCI profile entries, maturity check, and profiling update methods)
 */

use super::metadata::{Metadata, MetadataType};
use std::collections::HashMap;

/// Profile record tag values (`DataLayout::Tag` in HotSpot 25).
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DataLayoutTag {
    NoTag = 0,
    BitDataTag = 1,
    CounterDataTag = 2,
    JumpDataTag = 3,
    ReceiverTypeDataTag = 4,
    VirtualCallDataTag = 5,
    RetDataTag = 6,
    BranchDataTag = 7,
    MultiBranchDataTag = 8,
    ArgInfoDataTag = 9,
    CallTypeDataTag = 10,
    VirtualCallTypeDataTag = 11,
    ParametersTypeDataTag = 12,
    SpeculativeTrapDataTag = 13,
}

/// Header common to all profile entries (`DataLayout`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DataLayout {
    pub tag: DataLayoutTag,
    pub flags: u8,
    pub bci: u16,
    pub traps: u32,
}

impl DataLayout {
    pub const COUNTER_INCREMENT: u32 = 1;
    pub const CELL_SIZE: usize = size_of::<isize>();
    pub const FIRST_FLAG: u8 = 0;

    #[inline]
    pub const fn new(tag: DataLayoutTag, bci: u16) -> Self {
        Self {
            tag,
            flags: 0,
            bci,
            traps: 0,
        }
    }

    #[inline]
    pub const fn tag(&self) -> DataLayoutTag {
        self.tag
    }

    #[inline]
    pub const fn bci(&self) -> u16 {
        self.bci
    }

    #[inline]
    pub const fn flags(&self) -> u8 {
        self.flags
    }

    #[inline]
    pub const fn trap_state(&self) -> u32 {
        self.traps
    }

    #[inline]
    pub fn set_trap_state(&mut self, new_state: u32) {
        self.traps |= new_state;
    }

    #[inline]
    pub fn set_flag_at(&mut self, flag_number: u8) -> bool {
        let bit = 1u8 << flag_number;
        if (self.flags & bit) != 0 {
            false
        } else {
            self.flags |= bit;
            true
        }
    }

    #[inline]
    pub fn clear_flag_at(&mut self, flag_number: u8) -> bool {
        let bit = 1u8 << flag_number;
        if (self.flags & bit) == 0 {
            false
        } else {
            self.flags &= !bit;
            true
        }
    }

    #[inline]
    pub const fn flag_at(&self, flag_number: u8) -> bool {
        (self.flags & (1u8 << flag_number)) != 0
    }

    #[inline]
    pub const fn header_size_in_bytes() -> usize {
        8
    }

    #[inline]
    pub const fn compute_size_in_bytes(cell_count: usize) -> usize {
        Self::header_size_in_bytes() + cell_count * Self::CELL_SIZE
    }
}

/// `BitData`: holds per-BCI sticky flags (`null_seen`, `exception_handler_entered`, etc.).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BitData {
    pub header: DataLayout,
}

impl BitData {
    pub const NULL_SEEN_FLAG: u8 = DataLayout::FIRST_FLAG;
    pub const EXCEPTION_HANDLER_ENTERED_FLAG: u8 = Self::NULL_SEEN_FLAG + 1;
    pub const DEPRECATED_METHOD_CALLSITE_FLAG: u8 = Self::EXCEPTION_HANDLER_ENTERED_FLAG + 1;
    pub const EXCEPTION_SEEN_FLAG: u8 = Self::DEPRECATED_METHOD_CALLSITE_FLAG + 1;

    pub fn new(bci: u16) -> Self {
        Self {
            header: DataLayout::new(DataLayoutTag::BitDataTag, bci),
        }
    }

    #[inline]
    pub const fn null_seen(&self) -> bool {
        self.header.flag_at(Self::NULL_SEEN_FLAG)
    }

    #[inline]
    pub fn set_null_seen(&mut self) {
        self.header.set_flag_at(Self::NULL_SEEN_FLAG);
    }

    #[inline]
    pub const fn exception_handler_entered(&self) -> bool {
        self.header.flag_at(Self::EXCEPTION_HANDLER_ENTERED_FLAG)
    }

    #[inline]
    pub fn set_exception_handler_entered(&mut self) {
        self.header.set_flag_at(Self::EXCEPTION_HANDLER_ENTERED_FLAG);
    }

    #[inline]
    pub const fn exception_seen(&self) -> bool {
        self.header.flag_at(Self::EXCEPTION_SEEN_FLAG)
    }

    #[inline]
    pub fn set_exception_seen(&mut self) {
        self.header.set_flag_at(Self::EXCEPTION_SEEN_FLAG);
    }
}

/// `CounterData`: `BitData` plus an execution counter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CounterData {
    pub bit: BitData,
    pub count: u32,
}

impl CounterData {
    pub fn new(bci: u16) -> Self {
        Self {
            bit: BitData {
                header: DataLayout::new(DataLayoutTag::CounterDataTag, bci),
            },
            count: 0,
        }
    }

    #[inline]
    pub fn increment(&mut self) {
        self.count = self.count.saturating_add(DataLayout::COUNTER_INCREMENT);
    }

    #[inline]
    pub const fn count(&self) -> u32 {
        self.count
    }
}

/// `JumpData`: unconditional jump (`goto`/`goto_w`) taken counter + displacement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JumpData {
    pub header: DataLayout,
    pub taken: u32,
    pub displacement: i32,
}

impl JumpData {
    pub fn new(bci: u16, displacement: i32) -> Self {
        Self {
            header: DataLayout::new(DataLayoutTag::JumpDataTag, bci),
            taken: 0,
            displacement,
        }
    }

    #[inline]
    pub fn increment_taken(&mut self) {
        self.taken = self.taken.saturating_add(1);
    }
}

/// `BranchData`: conditional branch taken & not-taken counters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BranchData {
    pub jump: JumpData,
    pub not_taken: u32,
}

impl BranchData {
    pub fn new(bci: u16, displacement: i32) -> Self {
        Self {
            jump: JumpData {
                header: DataLayout::new(DataLayoutTag::BranchDataTag, bci),
                taken: 0,
                displacement,
            },
            not_taken: 0,
        }
    }

    #[inline]
    pub fn record_branch(&mut self, taken: bool) {
        if taken {
            self.jump.taken = self.jump.taken.saturating_add(1);
        } else {
            self.not_taken = self.not_taken.saturating_add(1);
        }
    }

    #[inline]
    pub const fn taken(&self) -> u32 {
        self.jump.taken
    }

    #[inline]
    pub const fn not_taken(&self) -> u32 {
        self.not_taken
    }

    /// Probability that the branch is taken in `[0.0, 1.0]`, or `0.5` if unexecuted.
    pub fn taken_probability(&self) -> f64 {
        let total = self.jump.taken as u64 + self.not_taken as u64;
        if total == 0 {
            0.5
        } else {
            (self.jump.taken as f64) / (total as f64)
        }
    }
}

/// Single `(klass_id, count)` row in a `ReceiverTypeData`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReceiverRow {
    pub receiver_klass: usize,
    pub count: u32,
}

/// `ReceiverTypeData`: records up to `TypeProfileWidth` (default 2) concrete receiver classes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReceiverTypeData {
    pub counter: CounterData,
    pub rows: Vec<ReceiverRow>,
    pub nonprofiled_count: u32,
}

impl ReceiverTypeData {
    pub const DEFAULT_ROW_LIMIT: usize = 2;

    pub fn new(bci: u16, row_limit: usize) -> Self {
        Self {
            counter: CounterData {
                bit: BitData {
                    header: DataLayout::new(DataLayoutTag::ReceiverTypeDataTag, bci),
                },
                count: 0,
            },
            rows: vec![ReceiverRow::default(); row_limit],
            nonprofiled_count: 0,
        }
    }

    /// Records a receiver observation (`klass_id == 0` marks `null_seen`).
    pub fn record_receiver(&mut self, klass_id: usize) {
        if klass_id == 0 {
            self.counter.bit.set_null_seen();
            return;
        }
        for row in &mut self.rows {
            if row.receiver_klass == klass_id {
                row.count = row.count.saturating_add(1);
                return;
            }
        }
        for row in &mut self.rows {
            if row.receiver_klass == 0 {
                row.receiver_klass = klass_id;
                row.count = 1;
                return;
            }
        }
        self.nonprofiled_count = self.nonprofiled_count.saturating_add(1);
    }

    /// True if exactly one concrete receiver klass has been observed and no overflow occurred.
    pub fn is_monomorphic(&self) -> bool {
        let non_empty = self.rows.iter().filter(|r| r.receiver_klass != 0).count();
        non_empty == 1 && self.nonprofiled_count == 0
    }

    /// True if more receiver types were seen than fit in `rows`.
    pub fn is_megamorphic(&self) -> bool {
        self.nonprofiled_count > 0
    }

    pub fn row_limit(&self) -> usize {
        self.rows.len()
    }
}

/// `VirtualCallData`: `ReceiverTypeData` for `invokevirtual` / `invokeinterface`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VirtualCallData {
    pub receiver_data: ReceiverTypeData,
    pub method_rows: Vec<(usize, u32)>,
}

impl VirtualCallData {
    pub fn new(bci: u16, row_limit: usize) -> Self {
        let mut rtd = ReceiverTypeData::new(bci, row_limit);
        rtd.counter.bit.header.tag = DataLayoutTag::VirtualCallDataTag;
        Self {
            receiver_data: rtd,
            method_rows: vec![(0, 0); row_limit],
        }
    }

    #[inline]
    pub fn record_call(&mut self, receiver_klass: usize, target_method: usize) {
        self.receiver_data.counter.increment();
        self.receiver_data.record_receiver(receiver_klass);
        if target_method != 0 {
            for (m, c) in &mut self.method_rows {
                if *m == target_method {
                    *c = c.saturating_add(1);
                    return;
                }
            }
            for (m, c) in &mut self.method_rows {
                if *m == 0 {
                    *m = target_method;
                    *c = 1;
                    return;
                }
            }
        }
    }
}

/// `RetData`: profiles target BCIs of legacy `ret` instructions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RetData {
    pub counter: CounterData,
    pub bci_rows: Vec<(i32, u32)>,
}

impl RetData {
    pub const ROW_LIMIT: usize = 3;
    pub const NO_BCI: i32 = -1;

    pub fn new(bci: u16) -> Self {
        Self {
            counter: CounterData {
                bit: BitData {
                    header: DataLayout::new(DataLayoutTag::RetDataTag, bci),
                },
                count: 0,
            },
            bci_rows: vec![(Self::NO_BCI, 0); Self::ROW_LIMIT],
        }
    }

    pub fn record_bci(&mut self, target_bci: i32) {
        self.counter.increment();
        for (b, c) in &mut self.bci_rows {
            if *b == target_bci {
                *c = c.saturating_add(1);
                return;
            }
        }
        for (b, c) in &mut self.bci_rows {
            if *b == Self::NO_BCI {
                *b = target_bci;
                *c = 1;
                return;
            }
        }
    }
}

/// `MultiBranchData`: profiles `tableswitch` / `lookupswitch` default + per-case counts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MultiBranchData {
    pub header: DataLayout,
    pub default_count: u32,
    pub default_displacement: i32,
    pub cases: Vec<(u32, i32)>,
}

impl MultiBranchData {
    pub fn new(bci: u16, default_displacement: i32, case_displacements: &[i32]) -> Self {
        Self {
            header: DataLayout::new(DataLayoutTag::MultiBranchDataTag, bci),
            default_count: 0,
            default_displacement,
            cases: case_displacements.iter().map(|&d| (0, d)).collect(),
        }
    }

    pub fn record_default(&mut self) {
        self.default_count = self.default_count.saturating_add(1);
    }

    pub fn record_case(&mut self, case_index: usize) {
        if let Some((count, _)) = self.cases.get_mut(case_index) {
            *count = count.saturating_add(1);
        }
    }

    pub fn number_of_cases(&self) -> usize {
        self.cases.len()
    }
}

/// `ArgInfoData`: tracks argument-modified bitmask for OSR / C2.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArgInfoData {
    pub header: DataLayout,
    pub arg_modified: Vec<u8>,
}

impl ArgInfoData {
    pub fn new(bci: u16, num_args: usize) -> Self {
        Self {
            header: DataLayout::new(DataLayoutTag::ArgInfoDataTag, bci),
            arg_modified: vec![0; num_args],
        }
    }

    pub fn set_arg_modified(&mut self, arg: usize, val: u8) {
        if let Some(slot) = self.arg_modified.get_mut(arg) {
            *slot = val;
        }
    }

    pub fn arg_modified(&self, arg: usize) -> u8 {
        self.arg_modified.get(arg).copied().unwrap_or(0)
    }
}

/// `ParametersTypeData`: records observed types for method parameters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParametersTypeData {
    pub header: DataLayout,
    /// `(stack_slot, observed_klass_id, null_seen)` per reference parameter.
    pub param_types: Vec<(u16, usize, bool)>,
}

impl ParametersTypeData {
    pub fn new(slots: &[u16]) -> Self {
        Self {
            header: DataLayout::new(DataLayoutTag::ParametersTypeDataTag, 0),
            param_types: slots.iter().map(|&s| (s, 0, false)).collect(),
        }
    }

    pub fn record_param_type(&mut self, idx: usize, klass_id: usize) {
        if let Some((_, k, null_seen)) = self.param_types.get_mut(idx) {
            if klass_id == 0 {
                *null_seen = true;
            } else if *k == 0 {
                *k = klass_id;
            } else if *k != klass_id {
                *k = usize::MAX; // dynamic / conflicting
            }
        }
    }
}

/// `SpeculativeTrapData`: records a speculative trap at a BCI tied to a callee method.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpeculativeTrapData {
    pub header: DataLayout,
    pub method_id: usize,
}

impl SpeculativeTrapData {
    pub fn new(bci: u16, method_id: usize) -> Self {
        Self {
            header: DataLayout::new(DataLayoutTag::SpeculativeTrapDataTag, bci),
            method_id,
        }
    }
}

/// Polymorphic profile record stored inside `MethodData`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProfileData {
    Bit(BitData),
    Counter(CounterData),
    Jump(JumpData),
    Branch(BranchData),
    ReceiverType(ReceiverTypeData),
    VirtualCall(VirtualCallData),
    Ret(RetData),
    MultiBranch(MultiBranchData),
    ArgInfo(ArgInfoData),
    ParametersType(ParametersTypeData),
    SpeculativeTrap(SpeculativeTrapData),
}

impl ProfileData {
    pub fn bci(&self) -> u16 {
        match self {
            Self::Bit(d) => d.header.bci,
            Self::Counter(d) => d.bit.header.bci,
            Self::Jump(d) => d.header.bci,
            Self::Branch(d) => d.jump.header.bci,
            Self::ReceiverType(d) => d.counter.bit.header.bci,
            Self::VirtualCall(d) => d.receiver_data.counter.bit.header.bci,
            Self::Ret(d) => d.counter.bit.header.bci,
            Self::MultiBranch(d) => d.header.bci,
            Self::ArgInfo(d) => d.header.bci,
            Self::ParametersType(d) => d.header.bci,
            Self::SpeculativeTrap(d) => d.header.bci,
        }
    }

    pub fn tag(&self) -> DataLayoutTag {
        match self {
            Self::Bit(_) => DataLayoutTag::BitDataTag,
            Self::Counter(_) => DataLayoutTag::CounterDataTag,
            Self::Jump(_) => DataLayoutTag::JumpDataTag,
            Self::Branch(_) => DataLayoutTag::BranchDataTag,
            Self::ReceiverType(_) => DataLayoutTag::ReceiverTypeDataTag,
            Self::VirtualCall(_) => DataLayoutTag::VirtualCallDataTag,
            Self::Ret(_) => DataLayoutTag::RetDataTag,
            Self::MultiBranch(_) => DataLayoutTag::MultiBranchDataTag,
            Self::ArgInfo(_) => DataLayoutTag::ArgInfoDataTag,
            Self::ParametersType(_) => DataLayoutTag::ParametersTypeDataTag,
            Self::SpeculativeTrap(_) => DataLayoutTag::SpeculativeTrapDataTag,
        }
    }
}

/// Compiler deoptimization & trap histogram (`MethodData::CompilerCounters`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompilerCounters {
    pub nof_decompiles: u32,
    pub nof_overflow_recompiles: u32,
    pub nof_overflow_traps: u32,
    pub trap_hist: [u8; Self::TRAP_HIST_LIMIT],
}

impl CompilerCounters {
    pub const TRAP_HIST_LIMIT: usize = 24;
    pub const TRAP_HIST_MASK: u32 = u8::MAX as u32;

    pub const fn new() -> Self {
        Self {
            nof_decompiles: 0,
            nof_overflow_recompiles: 0,
            nof_overflow_traps: 0,
            trap_hist: [0; Self::TRAP_HIST_LIMIT],
        }
    }

    pub fn trap_count(&self, reason: usize) -> u32 {
        if reason >= Self::TRAP_HIST_LIMIT {
            return 0;
        }
        let v = self.trap_hist[reason] as u32;
        if v == Self::TRAP_HIST_MASK {
            u32::MAX
        } else {
            v
        }
    }

    pub fn inc_trap_count(&mut self, reason: usize) -> u32 {
        if reason >= Self::TRAP_HIST_LIMIT {
            self.nof_overflow_traps = self.nof_overflow_traps.saturating_add(1);
            return Self::TRAP_HIST_MASK + self.nof_overflow_traps;
        }
        let next = (self.trap_hist[reason] as u32) + 1;
        if (next & Self::TRAP_HIST_MASK) != 0 {
            self.trap_hist[reason] = next as u8;
            next
        } else {
            self.nof_overflow_traps = self.nof_overflow_traps.saturating_add(1);
            Self::TRAP_HIST_MASK + self.nof_overflow_traps
        }
    }

    pub fn inc_decompile_count(&mut self) -> u32 {
        self.nof_decompiles = self.nof_decompiles.saturating_add(1);
        self.nof_decompiles
    }

    pub fn inc_overflow_recompile_count(&mut self) -> u32 {
        self.nof_overflow_recompiles = self.nof_overflow_recompiles.saturating_add(1);
        self.nof_overflow_recompiles
    }
}

impl Default for CompilerCounters {
    fn default() -> Self {
        Self::new()
    }
}

/// Whether a method has profiling-worthy bytecodes (`MethodData::WouldProfile`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WouldProfile {
    Unknown,
    NoProfile,
    Profile,
}

/// HotSpot MethodData Object (`MethodData`).
#[derive(Clone, Debug)]
pub struct MethodData {
    pub method_name: String,
    pub compiler_counters: CompilerCounters,
    // Interprocedural escape-analysis bitsets
    pub eflags: i64,
    pub arg_local: i64,
    pub arg_stack: i64,
    pub arg_returned: i64,
    // Tiered invocation / backedge counters
    pub invocation_counter: u32,
    pub backedge_counter: u32,
    pub invocation_counter_start: u32,
    pub backedge_counter_start: u32,
    pub tenure_traps: u32,
    pub num_loops: i16,
    pub num_blocks: i16,
    pub would_profile: WouldProfile,
    // Profile entries indexed by BCI
    pub entries: HashMap<u16, ProfileData>,
    extra_data: Vec<SpeculativeTrapData>,
    parameters_type_data: Option<ParametersTypeData>,
}

impl MethodData {
    pub const DEFAULT_MATURE_THRESHOLD: u32 = 1000;

    pub fn new(method_name: impl Into<String>) -> Self {
        Self {
            method_name: method_name.into(),
            compiler_counters: CompilerCounters::new(),
            eflags: 0,
            arg_local: 0,
            arg_stack: 0,
            arg_returned: 0,
            invocation_counter: 0,
            backedge_counter: 0,
            invocation_counter_start: 0,
            backedge_counter_start: 0,
            tenure_traps: 0,
            num_loops: 0,
            num_blocks: 0,
            would_profile: WouldProfile::Unknown,
            entries: HashMap::new(),
            extra_data: Vec::new(),
            parameters_type_data: None,
        }
    }

    pub fn reinitialize(&mut self) {
        self.compiler_counters = CompilerCounters::new();
        self.invocation_counter = 0;
        self.backedge_counter = 0;
        self.invocation_counter_start = 0;
        self.backedge_counter_start = 0;
        self.entries.clear();
        self.extra_data.clear();
    }

    #[inline]
    pub fn increment_invocation_counter(&mut self, delta: u32) -> u32 {
        self.invocation_counter = self.invocation_counter.saturating_add(delta);
        self.invocation_counter
    }

    #[inline]
    pub fn increment_backedge_counter(&mut self, delta: u32) -> u32 {
        self.backedge_counter = self.backedge_counter.saturating_add(delta);
        self.backedge_counter
    }

    /// HotSpot `MethodData::is_mature()`: true once enough samples have been gathered.
    #[inline]
    pub fn is_mature(&self) -> bool {
        self.invocation_counter.saturating_sub(self.invocation_counter_start)
            + self.backedge_counter.saturating_sub(self.backedge_counter_start)
            >= Self::DEFAULT_MATURE_THRESHOLD
    }

    pub fn insert_profile(&mut self, data: ProfileData) {
        self.entries.insert(data.bci(), data);
    }

    pub fn bci_to_data(&self, bci: u16) -> Option<&ProfileData> {
        self.entries.get(&bci)
    }

    pub fn bci_to_data_mut(&mut self, bci: u16) -> Option<&mut ProfileData> {
        self.entries.get_mut(&bci)
    }

    /// Records a branch outcome at `bci`, creating a `BranchData` entry if absent.
    pub fn record_branch(&mut self, bci: u16, displacement: i32, taken: bool) {
        let entry = self
            .entries
            .entry(bci)
            .or_insert_with(|| ProfileData::Branch(BranchData::new(bci, displacement)));
        if let ProfileData::Branch(b) = entry {
            b.record_branch(taken);
        }
    }

    /// Records a virtual/interface call receiver & target at `bci`.
    pub fn record_virtual_call(&mut self, bci: u16, receiver_klass: usize, target_method: usize) {
        let entry = self.entries.entry(bci).or_insert_with(|| {
            ProfileData::VirtualCall(VirtualCallData::new(bci, ReceiverTypeData::DEFAULT_ROW_LIMIT))
        });
        if let ProfileData::VirtualCall(vc) = entry {
            vc.record_call(receiver_klass, target_method);
        }
    }

    /// Records a speculative trap in the extra-data section.
    pub fn record_speculative_trap(&mut self, bci: u16, method_id: usize) {
        self.extra_data.push(SpeculativeTrapData::new(bci, method_id));
    }

    pub fn extra_data(&self) -> &[SpeculativeTrapData] {
        &self.extra_data
    }

    pub fn set_parameters_type_data(&mut self, ptd: ParametersTypeData) {
        self.parameters_type_data = Some(ptd);
    }

    pub fn parameters_type_data(&self) -> Option<&ParametersTypeData> {
        self.parameters_type_data.as_ref()
    }

    pub fn entry_count(&self) -> usize {
        self.entries.len()
    }
}

impl Metadata for MethodData {
    fn metadata_type(&self) -> MetadataType {
        MetadataType::MethodData
    }

    fn size_in_words(&self) -> usize {
        (size_of::<Self>() + self.entries.len() * size_of::<ProfileData>()) / size_of::<usize>()
    }

    fn internal_name(&self) -> &str {
        "{method data}"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn method_data_branch_and_virtual_call_profiling() {
        let mut mdo = MethodData::new("Foo.bar()V");
        assert!(!mdo.is_mature());
        mdo.increment_invocation_counter(1000);
        assert!(mdo.is_mature());

        for _ in 0..9 {
            mdo.record_branch(10, 24, true);
        }
        mdo.record_branch(10, 24, false);
        if let Some(ProfileData::Branch(b)) = mdo.bci_to_data(10) {
            assert_eq!(b.taken(), 9);
            assert_eq!(b.not_taken(), 1);
            assert!((b.taken_probability() - 0.9).abs() < 1e-9);
        } else {
            panic!("expected BranchData");
        }

        mdo.record_virtual_call(20, 0x100, 0xAAA);
        mdo.record_virtual_call(20, 0x100, 0xAAA);
        if let Some(ProfileData::VirtualCall(vc)) = mdo.bci_to_data(20) {
            assert!(vc.receiver_data.is_monomorphic());
            assert!(!vc.receiver_data.is_megamorphic());
            assert_eq!(vc.receiver_data.counter.count(), 2);
        } else {
            panic!("expected VirtualCallData");
        }

        // Add two more distinct receivers -> megamorphic
        mdo.record_virtual_call(20, 0x200, 0xBBB);
        mdo.record_virtual_call(20, 0x300, 0xCCC);
        if let Some(ProfileData::VirtualCall(vc)) = mdo.bci_to_data(20) {
            assert!(!vc.receiver_data.is_monomorphic());
            assert!(vc.receiver_data.is_megamorphic());
        }
    }

    #[test]
    fn compiler_counters_trap_histogram() {
        let mut cc = CompilerCounters::new();
        assert_eq!(cc.inc_trap_count(3), 1);
        assert_eq!(cc.trap_count(3), 1);
        assert_eq!(cc.inc_decompile_count(), 1);
    }
}
