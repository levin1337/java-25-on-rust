/*
 * Port of OpenJDK 25 HotSpot c1_Runtime1
 * (share/c1/c1_Runtime1.hpp / c1_Runtime1.cpp)
 */

/// Runtime1 slow-path stub identifiers (`Runtime1::StubID`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum StubId {
    NewInstanceId = 0,
    FastNewInstanceId = 1,
    FastNewInstanceInitCheckId = 2,
    NewTypeArrayId = 3,
    NewObjectArrayId = 4,
    NewMultiArrayId = 5,
    HandleExceptionNoUnwindId = 6,
    HandleExceptionId = 7,
    HandleExceptionFromCalleeId = 8,
    UnwindExceptionId = 9,
    ThrowArrayStoreExceptionId = 10,
    ThrowClassCastExceptionId = 11,
    ThrowIncompatibleClassChangeErrorId = 12,
    ThrowRangeCheckFailedId = 13,
    ThrowIndexExceptionId = 14,
    ThrowDiv0ExceptionId = 15,
    ThrowNullPointerExceptionId = 16,
    MonitorenterId = 17,
    MonitorenterNofpuId = 18,
    MonitorexitId = 19,
    MonitorexitNofpuId = 20,
    DeoptimizeId = 21,
    AccessFieldPatchingId = 22,
    LoadKlassPatchingId = 23,
    LoadMirrorPatchingId = 24,
    LoadAppendixPatchingId = 25,
    CounterOverflowId = 26,
    PredicateFailedTrapId = 27,
}

/// Port of HotSpot `Runtime1`.
pub struct Runtime1;

impl Runtime1 {
    pub fn name_for(id: StubId) -> &'static str {
        match id {
            StubId::NewInstanceId => "new_instance",
            StubId::FastNewInstanceId => "fast_new_instance",
            StubId::FastNewInstanceInitCheckId => "fast_new_instance_init_check",
            StubId::NewTypeArrayId => "new_type_array",
            StubId::NewObjectArrayId => "new_object_array",
            StubId::NewMultiArrayId => "new_multi_array",
            StubId::HandleExceptionNoUnwindId => "handle_exception_nofpu",
            StubId::HandleExceptionId => "handle_exception",
            StubId::HandleExceptionFromCalleeId => "handle_exception_from_callee",
            StubId::UnwindExceptionId => "unwind_exception",
            StubId::ThrowArrayStoreExceptionId => "throw_array_store_exception",
            StubId::ThrowClassCastExceptionId => "throw_class_cast_exception",
            StubId::ThrowIncompatibleClassChangeErrorId => "throw_incompatible_class_change_error",
            StubId::ThrowRangeCheckFailedId => "throw_range_check_failed",
            StubId::ThrowIndexExceptionId => "throw_index_exception",
            StubId::ThrowDiv0ExceptionId => "throw_div0_exception",
            StubId::ThrowNullPointerExceptionId => "throw_null_pointer_exception",
            StubId::MonitorenterId => "monitorenter",
            StubId::MonitorenterNofpuId => "monitorenter_nofpu",
            StubId::MonitorexitId => "monitorexit",
            StubId::MonitorexitNofpuId => "monitorexit_nofpu",
            StubId::DeoptimizeId => "deoptimize",
            StubId::AccessFieldPatchingId => "access_field_patching",
            StubId::LoadKlassPatchingId => "load_klass_patching",
            StubId::LoadMirrorPatchingId => "load_mirror_patching",
            StubId::LoadAppendixPatchingId => "load_appendix_patching",
            StubId::CounterOverflowId => "counter_overflow",
            StubId::PredicateFailedTrapId => "predicate_failed_trap",
        }
    }
}
