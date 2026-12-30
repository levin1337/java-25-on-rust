/*
 * Port of OpenJDK 25 HotSpot jvmFlagConstraintsCompiler
 * (share/runtime/flags/jvmFlagConstraintsCompiler.hpp / .cpp)
 */

use super::jvmFlag::{JVMFlagError, JVMFlagValue};

/// `CICompilerCount` must be >= 1 (and >= 2 when TieredCompilation is enabled in full VM).
pub fn CICompilerCountConstraintFunc(value: &JVMFlagValue, _verbose: bool) -> JVMFlagError {
    let JVMFlagValue::Intx(v) = *value else {
        return JVMFlagError::WRONG_FORMAT;
    };
    if v < 1 {
        return JVMFlagError::VIOLATES_CONSTRAINT;
    }
    JVMFlagError::SUCCESS
}

/// `CompileThreshold` must be non-negative.
pub fn CompileThresholdConstraintFunc(value: &JVMFlagValue, _verbose: bool) -> JVMFlagError {
    let JVMFlagValue::Intx(v) = *value else {
        return JVMFlagError::WRONG_FORMAT;
    };
    if v < 0 {
        return JVMFlagError::VIOLATES_CONSTRAINT;
    }
    JVMFlagError::SUCCESS
}

/// `ReservedCodeCacheSize` must be at least 4MB and at most 2GB on 64-bit platforms.
pub fn ReservedCodeCacheSizeConstraintFunc(value: &JVMFlagValue, _verbose: bool) -> JVMFlagError {
    let JVMFlagValue::Uintx(v) = *value else {
        return JVMFlagError::WRONG_FORMAT;
    };
    const MIN_CODE_CACHE: usize = 4 * 1024 * 1024;
    const MAX_CODE_CACHE: usize = 2 * 1024 * 1024 * 1024;
    if v < MIN_CODE_CACHE || v > MAX_CODE_CACHE {
        return JVMFlagError::VIOLATES_CONSTRAINT;
    }
    JVMFlagError::SUCCESS
}

/// `AllocatePrefetchStepSize` must be a positive multiple of 8.
pub fn AllocatePrefetchStepSizeConstraintFunc(value: &JVMFlagValue, _verbose: bool) -> JVMFlagError {
    let JVMFlagValue::Intx(v) = *value else {
        return JVMFlagError::WRONG_FORMAT;
    };
    if v <= 0 || (v % 8) != 0 {
        return JVMFlagError::VIOLATES_CONSTRAINT;
    }
    JVMFlagError::SUCCESS
}

/// `InteriorEntryAlignment` must be a power of 2 in [4, 64].
pub fn InteriorEntryAlignmentConstraintFunc(value: &JVMFlagValue, _verbose: bool) -> JVMFlagError {
    let JVMFlagValue::Intx(v) = *value else {
        return JVMFlagError::WRONG_FORMAT;
    };
    if v < 4 || v > 64 || !((v as usize).is_power_of_two()) {
        return JVMFlagError::VIOLATES_CONSTRAINT;
    }
    JVMFlagError::SUCCESS
}
