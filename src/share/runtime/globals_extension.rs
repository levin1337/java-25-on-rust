/*
 * Port of OpenJDK 25 HotSpot globals_extension.hpp (share/runtime/globals_extension.hpp)
 *
 * Provides FLAG_IS_DEFAULT / FLAG_IS_CMDLINE / FLAG_IS_ERGO / FLAG_SET_* helpers
 * operating on the global JVMFlag registry.
 */

use super::flags::jvmFlag::{JVMFlagError, JVMFlagOrigin, JVMFlagRegistry, JVMFlagValue};
use super::flags::jvmFlagAccess::JVMFlagAccess;

pub fn flag_is_default(name: &str) -> bool {
    JVMFlagRegistry::global()
        .read()
        .find_declared(name)
        .map(|f| f.is_default())
        .unwrap_or(true)
}

pub fn flag_is_ergo(name: &str) -> bool {
    JVMFlagRegistry::global()
        .read()
        .find_declared(name)
        .map(|f| f.is_ergonomic())
        .unwrap_or(false)
}

pub fn flag_is_cmdline(name: &str) -> bool {
    JVMFlagRegistry::global()
        .read()
        .find_declared(name)
        .map(|f| f.is_command_line())
        .unwrap_or(false)
}

pub fn flag_is_jimage_resource(name: &str) -> bool {
    JVMFlagRegistry::global()
        .read()
        .find_declared(name)
        .map(|f| f.is_jimage_resource())
        .unwrap_or(false)
}

pub fn flag_set_default(name: &str, value: JVMFlagValue) -> JVMFlagError {
    JVMFlagAccess::set_value(name, value, JVMFlagOrigin::DEFAULT)
}

pub fn flag_set_cmdline(name: &str, value: JVMFlagValue) -> JVMFlagError {
    JVMFlagAccess::set_value(name, value, JVMFlagOrigin::COMMAND_LINE)
}

pub fn flag_set_ergo(name: &str, value: JVMFlagValue) -> JVMFlagError {
    JVMFlagAccess::set_value(name, value, JVMFlagOrigin::ERGONOMIC)
}

pub fn flag_set_mgmt(name: &str, value: JVMFlagValue) -> JVMFlagError {
    JVMFlagAccess::set_value(name, value, JVMFlagOrigin::MANAGEMENT)
}
