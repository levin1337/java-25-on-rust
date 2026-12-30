/*
 * Port of OpenJDK 25 HotSpot jvmFlagConstraintsRuntime
 * (share/runtime/flags/jvmFlagConstraintsRuntime.hpp / .cpp)
 */

use super::jvmFlag::{JVMFlagError, JVMFlagValue};

/// `ObjectAlignmentInBytes` must be a power of 2 in [8, 256].
pub fn ObjectAlignmentInBytesConstraintFunc(value: &JVMFlagValue, _verbose: bool) -> JVMFlagError {
    let JVMFlagValue::Intx(v) = *value else {
        return JVMFlagError::WRONG_FORMAT;
    };
    if v < 8 || v > 256 || !((v as usize).is_power_of_two()) {
        return JVMFlagError::VIOLATES_CONSTRAINT;
    }
    JVMFlagError::SUCCESS
}

/// `ContendedPaddingWidth` must be a multiple of 8.
pub fn ContendedPaddingWidthConstraintFunc(value: &JVMFlagValue, _verbose: bool) -> JVMFlagError {
    let JVMFlagValue::Intx(v) = *value else {
        return JVMFlagError::WRONG_FORMAT;
    };
    if v < 0 || (v % 8) != 0 {
        return JVMFlagError::VIOLATES_CONSTRAINT;
    }
    JVMFlagError::SUCCESS
}

/// `NUMAInterleaveGranularity` must be a power of 2 and at least page size (4096).
pub fn NUMAInterleaveGranularityConstraintFunc(value: &JVMFlagValue, _verbose: bool) -> JVMFlagError {
    let JVMFlagValue::SizeT(v) = *value else {
        return JVMFlagError::WRONG_FORMAT;
    };
    if v < 4096 || !v.is_power_of_two() {
        return JVMFlagError::VIOLATES_CONSTRAINT;
    }
    JVMFlagError::SUCCESS
}

/// `LargePageSizeInBytes` must be 0 (default) or a power of 2 >= 4096.
pub fn LargePageSizeInBytesConstraintFunc(value: &JVMFlagValue, _verbose: bool) -> JVMFlagError {
    let JVMFlagValue::SizeT(v) = *value else {
        return JVMFlagError::WRONG_FORMAT;
    };
    if v != 0 && (v < 4096 || !v.is_power_of_two()) {
        return JVMFlagError::VIOLATES_CONSTRAINT;
    }
    JVMFlagError::SUCCESS
}

/// `PerfDataMemorySize` must be a multiple of 4096 and > 0.
pub fn PerfDataMemorySizeConstraintFunc(value: &JVMFlagValue, _verbose: bool) -> JVMFlagError {
    let JVMFlagValue::Intx(v) = *value else {
        return JVMFlagError::WRONG_FORMAT;
    };
    if v <= 0 || (v % 4096) != 0 {
        return JVMFlagError::VIOLATES_CONSTRAINT;
    }
    JVMFlagError::SUCCESS
}
