/*
 * Port of OpenJDK 25 HotSpot JVMFlagAccess (share/runtime/flags/jvmFlagAccess.hpp / jvmFlagAccess.cpp)
 *
 * Unified interface for typed reading and writing of JVM flags with:
 *   1. Type correctness checks
 *   2. Range checks (via JVMFlagLimit)
 *   3. Constraint checks (via JVMFlagLimit)
 *   4. Origin tracking (DEFAULT, COMMAND_LINE, ERGONOMIC, MANAGEMENT, etc.)
 */

use super::jvmFlag::{JVMFlagError, JVMFlagOrigin, JVMFlagRegistry, JVMFlagType, JVMFlagValue};
use super::jvmFlagLimit;

pub struct JVMFlagAccess;

impl JVMFlagAccess {
    pub fn get_value(name: &str) -> Result<JVMFlagValue, JVMFlagError> {
        let reg = JVMFlagRegistry::global().read();
        match reg.find_declared(name) {
            Some(flag) => Ok(flag.value.clone()),
            None => Err(JVMFlagError::INVALID_FLAG),
        }
    }

    pub fn get_bool(name: &str) -> Result<bool, JVMFlagError> {
        match Self::get_value(name)? {
            JVMFlagValue::Bool(v) => Ok(v),
            _ => Err(JVMFlagError::WRONG_FORMAT),
        }
    }

    pub fn get_int(name: &str) -> Result<i32, JVMFlagError> {
        match Self::get_value(name)? {
            JVMFlagValue::Int(v) => Ok(v),
            _ => Err(JVMFlagError::WRONG_FORMAT),
        }
    }

    pub fn get_uint(name: &str) -> Result<u32, JVMFlagError> {
        match Self::get_value(name)? {
            JVMFlagValue::Uint(v) => Ok(v),
            _ => Err(JVMFlagError::WRONG_FORMAT),
        }
    }

    pub fn get_intx(name: &str) -> Result<isize, JVMFlagError> {
        match Self::get_value(name)? {
            JVMFlagValue::Intx(v) => Ok(v),
            _ => Err(JVMFlagError::WRONG_FORMAT),
        }
    }

    pub fn get_uintx(name: &str) -> Result<usize, JVMFlagError> {
        match Self::get_value(name)? {
            JVMFlagValue::Uintx(v) => Ok(v),
            _ => Err(JVMFlagError::WRONG_FORMAT),
        }
    }

    pub fn get_uint64(name: &str) -> Result<u64, JVMFlagError> {
        match Self::get_value(name)? {
            JVMFlagValue::Uint64(v) => Ok(v),
            _ => Err(JVMFlagError::WRONG_FORMAT),
        }
    }

    pub fn get_size_t(name: &str) -> Result<usize, JVMFlagError> {
        match Self::get_value(name)? {
            JVMFlagValue::SizeT(v) => Ok(v),
            _ => Err(JVMFlagError::WRONG_FORMAT),
        }
    }

    pub fn get_double(name: &str) -> Result<f64, JVMFlagError> {
        match Self::get_value(name)? {
            JVMFlagValue::Double(v) => Ok(v),
            _ => Err(JVMFlagError::WRONG_FORMAT),
        }
    }

    pub fn get_ccstr(name: &str) -> Result<String, JVMFlagError> {
        match Self::get_value(name)? {
            JVMFlagValue::Ccstr(v) | JVMFlagValue::Ccstrlist(v) => Ok(v),
            _ => Err(JVMFlagError::WRONG_FORMAT),
        }
    }

    /// Core setter performing type, writability, range, and constraint validation.
    pub fn set_value(name: &str, new_value: JVMFlagValue, origin: JVMFlagOrigin) -> JVMFlagError {
        let mut reg = JVMFlagRegistry::global().write();
        let unlock_diag = reg.unlock_diagnostic();
        let unlock_exp = reg.unlock_experimental();

        let flag = match reg.find_declared_mut(name) {
            Some(f) => f,
            None => return JVMFlagError::INVALID_FLAG,
        };

        // Type check (ccstr and ccstrlist are compatible for setting)
        let type_matches = if flag.is_ccstr() {
            matches!(new_value, JVMFlagValue::Ccstr(_) | JVMFlagValue::Ccstrlist(_))
        } else {
            flag.flag_type == new_value.flag_type()
        };
        if !type_matches {
            return JVMFlagError::WRONG_FORMAT;
        }

        // Management/Attach-on-demand can only modify manageable flags
        if matches!(origin, JVMFlagOrigin::MANAGEMENT | JVMFlagOrigin::ATTACH_ON_DEMAND)
            && !flag.is_writeable()
        {
            return JVMFlagError::NON_WRITABLE;
        }

        // Locked diagnostic/experimental check for external origins
        if matches!(
            origin,
            JVMFlagOrigin::COMMAND_LINE | JVMFlagOrigin::ENVIRON_VAR | JVMFlagOrigin::CONFIG_FILE
        ) && !flag.is_unlocker()
            && !flag.is_unlocked(unlock_diag, unlock_exp)
        {
            return JVMFlagError::NON_WRITABLE;
        }

        // Range check
        let range_err = jvmFlagLimit::check_range_for(name, &new_value);
        if range_err != JVMFlagError::SUCCESS {
            return range_err;
        }

        // Constraint check
        let constraint_err = jvmFlagLimit::check_constraint_for(name, &new_value, false);
        if constraint_err != JVMFlagError::SUCCESS {
            return constraint_err;
        }

        flag.value = new_value;
        flag.set_origin(origin);
        JVMFlagError::SUCCESS
    }

    pub fn set_bool(name: &str, value: bool, origin: JVMFlagOrigin) -> JVMFlagError {
        Self::set_value(name, JVMFlagValue::Bool(value), origin)
    }

    pub fn set_int(name: &str, value: i32, origin: JVMFlagOrigin) -> JVMFlagError {
        Self::set_value(name, JVMFlagValue::Int(value), origin)
    }

    pub fn set_uint(name: &str, value: u32, origin: JVMFlagOrigin) -> JVMFlagError {
        Self::set_value(name, JVMFlagValue::Uint(value), origin)
    }

    pub fn set_intx(name: &str, value: isize, origin: JVMFlagOrigin) -> JVMFlagError {
        Self::set_value(name, JVMFlagValue::Intx(value), origin)
    }

    pub fn set_uintx(name: &str, value: usize, origin: JVMFlagOrigin) -> JVMFlagError {
        Self::set_value(name, JVMFlagValue::Uintx(value), origin)
    }

    pub fn set_uint64(name: &str, value: u64, origin: JVMFlagOrigin) -> JVMFlagError {
        Self::set_value(name, JVMFlagValue::Uint64(value), origin)
    }

    pub fn set_size_t(name: &str, value: usize, origin: JVMFlagOrigin) -> JVMFlagError {
        Self::set_value(name, JVMFlagValue::SizeT(value), origin)
    }

    pub fn set_double(name: &str, value: f64, origin: JVMFlagOrigin) -> JVMFlagError {
        Self::set_value(name, JVMFlagValue::Double(value), origin)
    }

    pub fn set_ccstr(name: &str, value: impl Into<String>, origin: JVMFlagOrigin) -> JVMFlagError {
        Self::set_value(name, JVMFlagValue::Ccstr(value.into()), origin)
    }

    /// Parses a textual value according to the declared flag type and sets it.
    pub fn set_from_string(name: &str, text: &str, origin: JVMFlagOrigin) -> JVMFlagError {
        let flag_type = {
            let reg = JVMFlagRegistry::global().read();
            match reg.find_declared(name) {
                Some(f) => f.flag_type,
                None => return JVMFlagError::INVALID_FLAG,
            }
        };

        let parsed = match flag_type {
            JVMFlagType::Bool => match text {
                "true" | "1" => JVMFlagValue::Bool(true),
                "false" | "0" => JVMFlagValue::Bool(false),
                _ => return JVMFlagError::WRONG_FORMAT,
            },
            JVMFlagType::Int => match text.parse::<i32>() {
                Ok(v) => JVMFlagValue::Int(v),
                Err(_) => return JVMFlagError::WRONG_FORMAT,
            },
            JVMFlagType::Uint => match text.parse::<u32>() {
                Ok(v) => JVMFlagValue::Uint(v),
                Err(_) => return JVMFlagError::WRONG_FORMAT,
            },
            JVMFlagType::Intx => match text.parse::<isize>() {
                Ok(v) => JVMFlagValue::Intx(v),
                Err(_) => return JVMFlagError::WRONG_FORMAT,
            },
            JVMFlagType::Uintx => match text.parse::<usize>() {
                Ok(v) => JVMFlagValue::Uintx(v),
                Err(_) => return JVMFlagError::WRONG_FORMAT,
            },
            JVMFlagType::Uint64 => match text.parse::<u64>() {
                Ok(v) => JVMFlagValue::Uint64(v),
                Err(_) => return JVMFlagError::WRONG_FORMAT,
            },
            JVMFlagType::SizeT => match text.parse::<usize>() {
                Ok(v) => JVMFlagValue::SizeT(v),
                Err(_) => return JVMFlagError::WRONG_FORMAT,
            },
            JVMFlagType::Double => match text.parse::<f64>() {
                Ok(v) => JVMFlagValue::Double(v),
                Err(_) => return JVMFlagError::WRONG_FORMAT,
            },
            JVMFlagType::Ccstr => JVMFlagValue::Ccstr(text.to_string()),
            JVMFlagType::Ccstrlist => JVMFlagValue::Ccstrlist(text.to_string()),
        };

        Self::set_value(name, parsed, origin)
    }

    pub fn check_range(name: &str) -> JVMFlagError {
        let reg = JVMFlagRegistry::global().read();
        match reg.find_declared(name) {
            Some(flag) => jvmFlagLimit::check_range_for(name, &flag.value),
            None => JVMFlagError::INVALID_FLAG,
        }
    }

    pub fn check_constraint(name: &str, verbose: bool) -> JVMFlagError {
        let reg = JVMFlagRegistry::global().read();
        match reg.find_declared(name) {
            Some(flag) => jvmFlagLimit::check_constraint_for(name, &flag.value, verbose),
            None => JVMFlagError::INVALID_FLAG,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_range_and_constraint_enforcement() {
        // ObjectAlignmentInBytes must be power of two in [8, 256]
        assert_eq!(
            JVMFlagAccess::set_intx("ObjectAlignmentInBytes", 4, JVMFlagOrigin::COMMAND_LINE),
            JVMFlagError::OUT_OF_BOUNDS
        );
        assert_eq!(
            JVMFlagAccess::set_intx("ObjectAlignmentInBytes", 12, JVMFlagOrigin::COMMAND_LINE),
            JVMFlagError::VIOLATES_CONSTRAINT
        );
        assert_eq!(
            JVMFlagAccess::set_intx("ObjectAlignmentInBytes", 16, JVMFlagOrigin::COMMAND_LINE),
            JVMFlagError::SUCCESS
        );
        assert_eq!(JVMFlagAccess::get_intx("ObjectAlignmentInBytes"), Ok(16));
        // Restore default
        assert_eq!(
            JVMFlagAccess::set_intx("ObjectAlignmentInBytes", 8, JVMFlagOrigin::DEFAULT),
            JVMFlagError::SUCCESS
        );
    }

    #[test]
    fn test_management_writability() {
        // Non-manageable flag rejected for MANAGEMENT origin
        assert_eq!(
            JVMFlagAccess::set_bool("TieredCompilation", false, JVMFlagOrigin::MANAGEMENT),
            JVMFlagError::NON_WRITABLE
        );
        // Manageable flag allowed for MANAGEMENT origin
        assert_eq!(
            JVMFlagAccess::set_bool("HeapDumpOnOutOfMemoryError", true, JVMFlagOrigin::MANAGEMENT),
            JVMFlagError::SUCCESS
        );
        assert_eq!(
            JVMFlagAccess::set_bool("HeapDumpOnOutOfMemoryError", false, JVMFlagOrigin::DEFAULT),
            JVMFlagError::SUCCESS
        );
    }
}
