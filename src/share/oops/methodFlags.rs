/*
 * Port of OpenJDK 25 HotSpot MethodFlags (share/oops/methodFlags.hpp, methodFlags.cpp)
 *
 * Atomically-updated runtime status flags for a Method (u4 _status).
 */

use std::fmt;
use std::sync::atomic::{AtomicU32, Ordering};

#[derive(Debug, Default)]
pub struct MethodFlags {
    status: AtomicU32,
}

impl Clone for MethodFlags {
    fn clone(&self) -> Self {
        Self {
            status: AtomicU32::new(self.status.load(Ordering::Relaxed)),
        }
    }
}

impl PartialEq for MethodFlags {
    fn eq(&self, other: &Self) -> bool {
        self.status.load(Ordering::Relaxed) == other.status.load(Ordering::Relaxed)
    }
}

impl Eq for MethodFlags {}

impl MethodFlags {
    pub const MISC_HAS_MONITOR_BYTECODES: u32 = 1 << 0;
    pub const MISC_HAS_JSRS: u32 = 1 << 1;
    pub const MISC_IS_OLD: u32 = 1 << 2;
    pub const MISC_IS_OBSOLETE: u32 = 1 << 3;
    pub const MISC_IS_DELETED: u32 = 1 << 4;
    pub const MISC_IS_PREFIXED_NATIVE: u32 = 1 << 5;
    pub const MISC_MONITOR_MATCHING: u32 = 1 << 6;
    pub const MISC_QUEUED_FOR_COMPILATION: u32 = 1 << 7;
    pub const MISC_IS_NOT_C2_COMPILABLE: u32 = 1 << 8;
    pub const MISC_IS_NOT_C1_COMPILABLE: u32 = 1 << 9;
    pub const MISC_IS_NOT_C2_OSR_COMPILABLE: u32 = 1 << 10;
    pub const MISC_FORCE_INLINE: u32 = 1 << 11;
    pub const MISC_DONT_INLINE: u32 = 1 << 12;
    pub const MISC_HAS_LOOPS_FLAG: u32 = 1 << 13;
    pub const MISC_HAS_LOOPS_FLAG_INIT: u32 = 1 << 14;
    pub const MISC_ON_STACK_FLAG: u32 = 1 << 15;

    #[inline]
    pub const fn new() -> Self {
        Self {
            status: AtomicU32::new(0),
        }
    }

    #[inline]
    pub const fn from_raw(raw: u32) -> Self {
        Self {
            status: AtomicU32::new(raw),
        }
    }

    #[inline]
    pub fn as_int(&self) -> u32 {
        self.status.load(Ordering::Acquire)
    }

    #[inline]
    pub fn atomic_set_bits(&self, bits: u32) {
        self.status.fetch_or(bits, Ordering::SeqCst);
    }

    #[inline]
    pub fn atomic_clear_bits(&self, bits: u32) {
        self.status.fetch_and(!bits, Ordering::SeqCst);
    }

    #[inline]
    fn get(&self, bit: u32) -> bool {
        (self.as_int() & bit) != 0
    }

    #[inline]
    fn set(&self, bit: u32, b: bool) {
        if b {
            self.atomic_set_bits(bit);
        } else {
            self.atomic_clear_bits(bit);
        }
    }

    pub fn has_monitor_bytecodes(&self) -> bool { self.get(Self::MISC_HAS_MONITOR_BYTECODES) }
    pub fn set_has_monitor_bytecodes(&self, b: bool) { self.set(Self::MISC_HAS_MONITOR_BYTECODES, b); }

    pub fn has_jsrs(&self) -> bool { self.get(Self::MISC_HAS_JSRS) }
    pub fn set_has_jsrs(&self, b: bool) { self.set(Self::MISC_HAS_JSRS, b); }

    pub fn is_old(&self) -> bool { self.get(Self::MISC_IS_OLD) }
    pub fn set_is_old(&self, b: bool) { self.set(Self::MISC_IS_OLD, b); }

    pub fn is_obsolete(&self) -> bool { self.get(Self::MISC_IS_OBSOLETE) }
    pub fn set_is_obsolete(&self, b: bool) { self.set(Self::MISC_IS_OBSOLETE, b); }

    pub fn is_deleted(&self) -> bool { self.get(Self::MISC_IS_DELETED) }
    pub fn set_is_deleted(&self, b: bool) { self.set(Self::MISC_IS_DELETED, b); }

    pub fn is_prefixed_native(&self) -> bool { self.get(Self::MISC_IS_PREFIXED_NATIVE) }
    pub fn set_is_prefixed_native(&self, b: bool) { self.set(Self::MISC_IS_PREFIXED_NATIVE, b); }

    pub fn monitor_matching(&self) -> bool { self.get(Self::MISC_MONITOR_MATCHING) }
    pub fn set_monitor_matching(&self, b: bool) { self.set(Self::MISC_MONITOR_MATCHING, b); }

    pub fn queued_for_compilation(&self) -> bool { self.get(Self::MISC_QUEUED_FOR_COMPILATION) }
    pub fn set_queued_for_compilation(&self, b: bool) { self.set(Self::MISC_QUEUED_FOR_COMPILATION, b); }

    pub fn is_not_c2_compilable(&self) -> bool { self.get(Self::MISC_IS_NOT_C2_COMPILABLE) }
    pub fn set_is_not_c2_compilable(&self, b: bool) { self.set(Self::MISC_IS_NOT_C2_COMPILABLE, b); }

    pub fn is_not_c1_compilable(&self) -> bool { self.get(Self::MISC_IS_NOT_C1_COMPILABLE) }
    pub fn set_is_not_c1_compilable(&self, b: bool) { self.set(Self::MISC_IS_NOT_C1_COMPILABLE, b); }

    pub fn is_not_c2_osr_compilable(&self) -> bool { self.get(Self::MISC_IS_NOT_C2_OSR_COMPILABLE) }
    pub fn set_is_not_c2_osr_compilable(&self, b: bool) { self.set(Self::MISC_IS_NOT_C2_OSR_COMPILABLE, b); }

    pub fn force_inline(&self) -> bool { self.get(Self::MISC_FORCE_INLINE) }
    pub fn set_force_inline(&self, b: bool) { self.set(Self::MISC_FORCE_INLINE, b); }

    pub fn dont_inline(&self) -> bool { self.get(Self::MISC_DONT_INLINE) }
    pub fn set_dont_inline(&self, b: bool) { self.set(Self::MISC_DONT_INLINE, b); }

    pub fn has_loops_flag(&self) -> bool { self.get(Self::MISC_HAS_LOOPS_FLAG) }
    pub fn set_has_loops_flag(&self, b: bool) { self.set(Self::MISC_HAS_LOOPS_FLAG, b); }

    pub fn has_loops_flag_init(&self) -> bool { self.get(Self::MISC_HAS_LOOPS_FLAG_INIT) }
    pub fn set_has_loops_flag_init(&self, b: bool) { self.set(Self::MISC_HAS_LOOPS_FLAG_INIT, b); }

    pub fn on_stack_flag(&self) -> bool { self.get(Self::MISC_ON_STACK_FLAG) }
    pub fn set_on_stack_flag(&self, b: bool) { self.set(Self::MISC_ON_STACK_FLAG, b); }
}

impl fmt::Display for MethodFlags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "MethodFlags(0x{:08x})", self.as_int())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn method_flags_atomic_ops() {
        let mf = MethodFlags::new();
        mf.set_has_monitor_bytecodes(true);
        mf.set_force_inline(true);
        mf.set_on_stack_flag(true);
        assert!(mf.has_monitor_bytecodes());
        assert!(mf.force_inline());
        assert!(mf.on_stack_flag());
        assert_eq!(
            mf.as_int(),
            MethodFlags::MISC_HAS_MONITOR_BYTECODES
                | MethodFlags::MISC_FORCE_INLINE
                | MethodFlags::MISC_ON_STACK_FLAG
        );
        mf.set_force_inline(false);
        assert!(!mf.force_inline());
    }
}
