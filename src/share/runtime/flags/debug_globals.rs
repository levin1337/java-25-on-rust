/*
 * Port of OpenJDK 25 HotSpot debug_globals.hpp (share/runtime/flags/debug_globals.hpp)
 *
 * Defines debug/develop diagnostic flags used in non-product builds.
 */

use super::jvmFlag::{JVMFlag, JVMFlagRegistry, JVMFlagValue};

pub const DEFAULT_VERIFY_OOPS: bool = false;
pub const DEFAULT_CHECK_JNI_CALLS: bool = false;
pub const DEFAULT_TRACE_SAFEPOINTS: bool = false;
pub const DEFAULT_PRINT_LOCK_STACK: bool = false;

/// Registers debug/develop flags into the global `JVMFlagRegistry`.
pub fn register_debug_globals() {
    let mut reg = JVMFlagRegistry::global().write();
    let debug_flags = [
        JVMFlag::new(
            "VerifyOops",
            JVMFlagValue::Bool(DEFAULT_VERIFY_OOPS),
            JVMFlag::KIND_DEVELOP,
            "Do plausibility checks for oops",
        ),
        JVMFlag::new(
            "CheckJNICalls",
            JVMFlagValue::Bool(DEFAULT_CHECK_JNI_CALLS),
            JVMFlag::KIND_PRODUCT,
            "Verify all arguments to JNI calls",
        ),
        JVMFlag::new(
            "TraceSafepoints",
            JVMFlagValue::Bool(DEFAULT_TRACE_SAFEPOINTS),
            JVMFlag::KIND_DEVELOP,
            "Trace safepoint entry and exit",
        ),
        JVMFlag::new(
            "PrintLockStack",
            JVMFlagValue::Bool(DEFAULT_PRINT_LOCK_STACK),
            JVMFlag::KIND_DEVELOP,
            "Print per-thread lightweight lock stack diagnostics",
        ),
    ];
    for flag in debug_flags {
        if reg.find_declared(&flag.name).is_none() {
            reg.register(flag);
        }
    }
}
