/*
 * Port of OpenJDK 25 HotSpot FlagSetting (share/runtime/flags/flagSetting.hpp)
 *
 * RAII guards for temporarily overriding a flag variable or named JVMFlag
 * and automatically restoring the original value on scope exit.
 */

use super::jvmFlag::{JVMFlagOrigin, JVMFlagRegistry, JVMFlagValue};

/// RAII guard mirroring HotSpot's `FlagSetting` / `UIntFlagSetting` / `SizeTFlagSetting`.
pub struct FlagSetting<'a, T: Copy> {
    target: &'a mut T,
    saved: T,
}

impl<'a, T: Copy> FlagSetting<'a, T> {
    pub fn new(target: &'a mut T, new_value: T) -> Self {
        let saved = *target;
        *target = new_value;
        Self { target, saved }
    }

    pub fn saved(&self) -> T {
        self.saved
    }
}

impl<T: Copy> Drop for FlagSetting<'_, T> {
    fn drop(&mut self) {
        *self.target = self.saved;
    }
}

/// RAII guard that temporarily modifies a named flag in `JVMFlagRegistry`
/// and restores both its previous value and origin when dropped.
pub struct JVMFlagGuard {
    name: String,
    saved_value: Option<JVMFlagValue>,
    saved_origin: JVMFlagOrigin,
}

impl JVMFlagGuard {
    pub fn new(name: impl Into<String>, new_value: JVMFlagValue, origin: JVMFlagOrigin) -> Self {
        let name = name.into();
        let mut reg = JVMFlagRegistry::global().write();
        if let Some(flag) = reg.find_declared_mut(&name) {
            let saved_value = Some(flag.value.clone());
            let saved_origin = flag.get_origin();
            flag.value = new_value;
            flag.set_origin(origin);
            Self {
                name,
                saved_value,
                saved_origin,
            }
        } else {
            Self {
                name,
                saved_value: None,
                saved_origin: JVMFlagOrigin::DEFAULT,
            }
        }
    }
}

impl Drop for JVMFlagGuard {
    fn drop(&mut self) {
        if let Some(saved) = self.saved_value.take() {
            let mut reg = JVMFlagRegistry::global().write();
            if let Some(flag) = reg.find_declared_mut(&self.name) {
                flag.value = saved;
                flag.set_origin(self.saved_origin);
            }
        }
    }
}
