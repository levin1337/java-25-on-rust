/*
 * Port of OpenJDK 25 HotSpot interfaceSupport
 * (share/runtime/interfaceSupport.inline.hpp / interfaceSupport.cpp)
 *
 * Thread state transition guards (`ThreadInVMfromJava`, `ThreadToNativeFromVM`,
 * `ThreadInVMfromNative`, `ThreadBlockInVM`) coordinating with safepoints.
 */

use super::safepoint::SafepointSynchronize;
use std::sync::atomic::{AtomicU8, Ordering};

/// HotSpot `JavaThreadState` values used across VM/Java/Native/Blocked transitions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum JavaThreadState {
    Uninitialized = 0,
    New = 2,
    InNative = 4,
    InNativeTrans = 5,
    InVm = 6,
    InVmTrans = 7,
    InJava = 8,
    InJavaTrans = 9,
    Blocked = 10,
    BlockedTrans = 11,
}

impl JavaThreadState {
    pub fn from_u8(v: u8) -> Self {
        match v {
            2 => Self::New,
            4 => Self::InNative,
            5 => Self::InNativeTrans,
            6 => Self::InVm,
            7 => Self::InVmTrans,
            8 => Self::InJava,
            9 => Self::InJavaTrans,
            10 => Self::Blocked,
            11 => Self::BlockedTrans,
            _ => Self::Uninitialized,
        }
    }
}

/// Thread state holder for transition guards.
pub struct ThreadStateSlot {
    state: AtomicU8,
}

impl ThreadStateSlot {
    pub const fn new(initial: JavaThreadState) -> Self {
        Self {
            state: AtomicU8::new(initial as u8),
        }
    }

    #[inline]
    pub fn get(&self) -> JavaThreadState {
        JavaThreadState::from_u8(self.state.load(Ordering::Acquire))
    }

    #[inline]
    pub fn set(&self, state: JavaThreadState) {
        self.state.store(state as u8, Ordering::Release);
    }
}

/// Transitions a thread from `InJava` to `InVm` and restores `InJava` on drop.
pub struct ThreadInVMfromJava<'a> {
    slot: &'a ThreadStateSlot,
}

impl<'a> ThreadInVMfromJava<'a> {
    pub fn new(slot: &'a ThreadStateSlot) -> Self {
        slot.set(JavaThreadState::InJavaTrans);
        slot.set(JavaThreadState::InVm);
        Self { slot }
    }
}

impl Drop for ThreadInVMfromJava<'_> {
    fn drop(&mut self) {
        self.slot.set(JavaThreadState::InVmTrans);
        let _ = SafepointSynchronize::global().is_at_safepoint();
        self.slot.set(JavaThreadState::InJava);
    }
}

/// Transitions a thread from `InVm` to `InNative` and restores `InVm` on drop.
pub struct ThreadToNativeFromVM<'a> {
    slot: &'a ThreadStateSlot,
}

impl<'a> ThreadToNativeFromVM<'a> {
    pub fn new(slot: &'a ThreadStateSlot) -> Self {
        slot.set(JavaThreadState::InNative);
        Self { slot }
    }
}

impl Drop for ThreadToNativeFromVM<'_> {
    fn drop(&mut self) {
        self.slot.set(JavaThreadState::InNativeTrans);
        let _ = SafepointSynchronize::global().is_at_safepoint();
        self.slot.set(JavaThreadState::InVm);
    }
}

/// Transitions a thread from `InNative` to `InVm` and restores `InNative` on drop.
pub struct ThreadInVMfromNative<'a> {
    slot: &'a ThreadStateSlot,
}

impl<'a> ThreadInVMfromNative<'a> {
    pub fn new(slot: &'a ThreadStateSlot) -> Self {
        slot.set(JavaThreadState::InNativeTrans);
        slot.set(JavaThreadState::InVm);
        Self { slot }
    }
}

impl Drop for ThreadInVMfromNative<'_> {
    fn drop(&mut self) {
        self.slot.set(JavaThreadState::InNative);
    }
}

/// Transitions a thread from `InVm` to `Blocked` and restores `InVm` on drop.
pub struct ThreadBlockInVM<'a> {
    slot: &'a ThreadStateSlot,
}

impl<'a> ThreadBlockInVM<'a> {
    pub fn new(slot: &'a ThreadStateSlot) -> Self {
        slot.set(JavaThreadState::Blocked);
        Self { slot }
    }
}

impl Drop for ThreadBlockInVM<'_> {
    fn drop(&mut self) {
        self.slot.set(JavaThreadState::BlockedTrans);
        let _ = SafepointSynchronize::global().is_at_safepoint();
        self.slot.set(JavaThreadState::InVm);
    }
}
