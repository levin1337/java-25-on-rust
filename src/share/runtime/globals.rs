/*
 * Port of OpenJDK 25 HotSpot globals.hpp / globals.cpp (share/runtime/globals.hpp)
 *
 * Exposes typed accessors and defaults for core HotSpot runtime global flags,
 * backed by the `flags::jvmFlag` registry and `JVMFlagAccess`.
 */

use super::flags::jvmFlag::{JVMFlagError, JVMFlagOrigin};
use super::flags::jvmFlagAccess::JVMFlagAccess;

/// Locking mode constants matching OpenJDK 25 `LockingMode`.
pub const LM_MONITOR: i32 = 0;
pub const LM_LIGHTWEIGHT: i32 = 2;

/// Runtime globals facade mirroring HotSpot global flag variables.
pub struct RuntimeGlobals;

impl RuntimeGlobals {
    pub fn use_compressed_oops() -> bool {
        JVMFlagAccess::get_bool("UseCompressedOops").unwrap_or(true)
    }

    pub fn use_compressed_class_pointers() -> bool {
        JVMFlagAccess::get_bool("UseCompressedClassPointers").unwrap_or(true)
    }

    pub fn object_alignment_in_bytes() -> isize {
        JVMFlagAccess::get_intx("ObjectAlignmentInBytes").unwrap_or(8)
    }

    pub fn initial_heap_size() -> usize {
        JVMFlagAccess::get_size_t("InitialHeapSize").unwrap_or(16 * 1024 * 1024)
    }

    pub fn max_heap_size() -> usize {
        JVMFlagAccess::get_size_t("MaxHeapSize").unwrap_or(256 * 1024 * 1024)
    }

    pub fn thread_stack_size() -> isize {
        JVMFlagAccess::get_intx("ThreadStackSize").unwrap_or(1024)
    }

    pub fn vm_thread_stack_size() -> isize {
        JVMFlagAccess::get_intx("VMThreadStackSize").unwrap_or(1024)
    }

    pub fn active_processor_count() -> i32 {
        JVMFlagAccess::get_int("ActiveProcessorCount").unwrap_or(-1)
    }

    pub fn locking_mode() -> i32 {
        JVMFlagAccess::get_int("LockingMode").unwrap_or(LM_LIGHTWEIGHT)
    }

    pub fn tiered_compilation() -> bool {
        JVMFlagAccess::get_bool("TieredCompilation").unwrap_or(true)
    }

    pub fn ci_compiler_count() -> isize {
        JVMFlagAccess::get_intx("CICompilerCount").unwrap_or(2)
    }

    pub fn compile_threshold() -> isize {
        JVMFlagAccess::get_intx("CompileThreshold").unwrap_or(10000)
    }

    pub fn safepoint_timeout() -> bool {
        JVMFlagAccess::get_bool("SafepointTimeout").unwrap_or(false)
    }

    pub fn safepoint_timeout_delay() -> isize {
        JVMFlagAccess::get_intx("SafepointTimeoutDelay").unwrap_or(10000)
    }

    pub fn guaranteed_safepoint_interval() -> isize {
        JVMFlagAccess::get_intx("GuaranteedSafepointInterval").unwrap_or(1000)
    }

    pub fn async_deflation_interval() -> isize {
        JVMFlagAccess::get_intx("AsyncDeflationInterval").unwrap_or(250)
    }

    pub fn monitor_deflation_max() -> isize {
        JVMFlagAccess::get_intx("MonitorDeflationMax").unwrap_or(1_000_000)
    }

    pub fn set_locking_mode(mode: i32, origin: JVMFlagOrigin) -> JVMFlagError {
        JVMFlagAccess::set_int("LockingMode", mode, origin)
    }

    pub fn set_max_heap_size(bytes: usize, origin: JVMFlagOrigin) -> JVMFlagError {
        JVMFlagAccess::set_size_t("MaxHeapSize", bytes, origin)
    }
}
