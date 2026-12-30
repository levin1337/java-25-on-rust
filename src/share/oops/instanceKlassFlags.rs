/*
 * Port of OpenJDK 25 HotSpot InstanceKlassFlags (share/oops/instanceKlassFlags.hpp)
 *
 * Separates parse-time immutable `_flags` (u16) from runtime atomically-updated
 * `_status` (AtomicU8) matching HotSpot 25's `IK_FLAGS_DO` and `IK_STATUS_DO`.
 */

use std::fmt;
use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Debug, Default)]
pub struct InstanceKlassFlags {
    flags: u16,
    status: AtomicU8,
}

impl Clone for InstanceKlassFlags {
    fn clone(&self) -> Self {
        Self {
            flags: self.flags,
            status: AtomicU8::new(self.status.load(Ordering::Relaxed)),
        }
    }
}

impl PartialEq for InstanceKlassFlags {
    fn eq(&self, other: &Self) -> bool {
        self.flags == other.flags
            && self.status.load(Ordering::Relaxed) == other.status.load(Ordering::Relaxed)
    }
}

impl Eq for InstanceKlassFlags {}

impl InstanceKlassFlags {
    // IK_FLAGS_DO (u2 _flags)
    pub const MISC_REWRITTEN: u16 = 1 << 0;
    pub const MISC_HAS_NONSTATIC_FIELDS: u16 = 1 << 1;
    pub const MISC_SHOULD_VERIFY_CLASS: u16 = 1 << 2;
    pub const MISC_IS_CONTENDED: u16 = 1 << 3;
    pub const MISC_HAS_NONSTATIC_CONCRETE_METHODS: u16 = 1 << 4;
    pub const MISC_DECLARES_NONSTATIC_CONCRETE_METHODS: u16 = 1 << 5;
    pub const MISC_SHARED_LOADING_FAILED: u16 = 1 << 6;
    pub const MISC_DEFINED_BY_BOOT_LOADER: u16 = 1 << 7;
    pub const MISC_DEFINED_BY_PLATFORM_LOADER: u16 = 1 << 8;
    pub const MISC_DEFINED_BY_APP_LOADER: u16 = 1 << 9;
    pub const MISC_HAS_CONTENDED_ANNOTATIONS: u16 = 1 << 10;
    pub const MISC_HAS_LOCALVARIABLE_TABLE: u16 = 1 << 11;
    pub const MISC_HAS_MIRANDA_METHODS: u16 = 1 << 12;
    pub const MISC_HAS_FINAL_METHOD: u16 = 1 << 13;

    // IK_STATUS_DO (u1 _status)
    pub const MISC_IS_BEING_REDEFINED: u8 = 1 << 0;
    pub const MISC_HAS_RESOLVED_METHODS: u8 = 1 << 1;
    pub const MISC_HAS_BEEN_REDEFINED: u8 = 1 << 2;
    pub const MISC_IS_SCRATCH_CLASS: u8 = 1 << 3;
    pub const MISC_IS_MARKED_DEPENDENT: u8 = 1 << 4;
    pub const MISC_HAS_INIT_DEPS_PROCESSED: u8 = 1 << 5;

    pub const BUILTIN_LOADER_TYPE_BITS: u16 = Self::MISC_DEFINED_BY_BOOT_LOADER
        | Self::MISC_DEFINED_BY_PLATFORM_LOADER
        | Self::MISC_DEFINED_BY_APP_LOADER;

    #[inline]
    pub const fn new() -> Self {
        Self {
            flags: 0,
            status: AtomicU8::new(0),
        }
    }

    #[inline]
    pub const fn flags_raw(&self) -> u16 {
        self.flags
    }

    #[inline]
    pub fn status_raw(&self) -> u8 {
        self.status.load(Ordering::Acquire)
    }

    // Parse-time flag getters / setters
    #[inline]
    pub const fn rewritten(&self) -> bool {
        (self.flags & Self::MISC_REWRITTEN) != 0
    }
    #[inline]
    pub fn set_rewritten(&mut self, b: bool) {
        if b {
            self.flags |= Self::MISC_REWRITTEN;
        }
    }

    #[inline]
    pub const fn has_nonstatic_fields(&self) -> bool {
        (self.flags & Self::MISC_HAS_NONSTATIC_FIELDS) != 0
    }
    #[inline]
    pub fn set_has_nonstatic_fields(&mut self, b: bool) {
        if b {
            self.flags |= Self::MISC_HAS_NONSTATIC_FIELDS;
        }
    }

    #[inline]
    pub const fn should_verify_class(&self) -> bool {
        (self.flags & Self::MISC_SHOULD_VERIFY_CLASS) != 0
    }
    #[inline]
    pub fn set_should_verify_class(&mut self, b: bool) {
        if b {
            self.flags |= Self::MISC_SHOULD_VERIFY_CLASS;
        }
    }

    #[inline]
    pub const fn is_contended(&self) -> bool {
        (self.flags & Self::MISC_IS_CONTENDED) != 0
    }
    #[inline]
    pub fn set_is_contended(&mut self, b: bool) {
        if b {
            self.flags |= Self::MISC_IS_CONTENDED;
        }
    }

    #[inline]
    pub const fn has_nonstatic_concrete_methods(&self) -> bool {
        (self.flags & Self::MISC_HAS_NONSTATIC_CONCRETE_METHODS) != 0
    }
    #[inline]
    pub fn set_has_nonstatic_concrete_methods(&mut self, b: bool) {
        if b {
            self.flags |= Self::MISC_HAS_NONSTATIC_CONCRETE_METHODS;
        }
    }

    #[inline]
    pub const fn declares_nonstatic_concrete_methods(&self) -> bool {
        (self.flags & Self::MISC_DECLARES_NONSTATIC_CONCRETE_METHODS) != 0
    }
    #[inline]
    pub fn set_declares_nonstatic_concrete_methods(&mut self, b: bool) {
        if b {
            self.flags |= Self::MISC_DECLARES_NONSTATIC_CONCRETE_METHODS;
        }
    }

    #[inline]
    pub const fn shared_loading_failed(&self) -> bool {
        (self.flags & Self::MISC_SHARED_LOADING_FAILED) != 0
    }
    #[inline]
    pub fn set_shared_loading_failed(&mut self, b: bool) {
        if b {
            self.flags |= Self::MISC_SHARED_LOADING_FAILED;
        }
    }

    #[inline]
    pub const fn defined_by_boot_loader(&self) -> bool {
        (self.flags & Self::MISC_DEFINED_BY_BOOT_LOADER) != 0
    }
    #[inline]
    pub fn set_defined_by_boot_loader(&mut self, b: bool) {
        if b {
            self.flags |= Self::MISC_DEFINED_BY_BOOT_LOADER;
        }
    }

    #[inline]
    pub const fn defined_by_platform_loader(&self) -> bool {
        (self.flags & Self::MISC_DEFINED_BY_PLATFORM_LOADER) != 0
    }
    #[inline]
    pub fn set_defined_by_platform_loader(&mut self, b: bool) {
        if b {
            self.flags |= Self::MISC_DEFINED_BY_PLATFORM_LOADER;
        }
    }

    #[inline]
    pub const fn defined_by_app_loader(&self) -> bool {
        (self.flags & Self::MISC_DEFINED_BY_APP_LOADER) != 0
    }
    #[inline]
    pub fn set_defined_by_app_loader(&mut self, b: bool) {
        if b {
            self.flags |= Self::MISC_DEFINED_BY_APP_LOADER;
        }
    }

    #[inline]
    pub const fn defined_by_other_loaders(&self) -> bool {
        (self.flags & Self::BUILTIN_LOADER_TYPE_BITS) == 0
    }

    #[inline]
    pub const fn has_contended_annotations(&self) -> bool {
        (self.flags & Self::MISC_HAS_CONTENDED_ANNOTATIONS) != 0
    }
    #[inline]
    pub fn set_has_contended_annotations(&mut self, b: bool) {
        if b {
            self.flags |= Self::MISC_HAS_CONTENDED_ANNOTATIONS;
        }
    }

    #[inline]
    pub const fn has_localvariable_table(&self) -> bool {
        (self.flags & Self::MISC_HAS_LOCALVARIABLE_TABLE) != 0
    }
    #[inline]
    pub fn set_has_localvariable_table(&mut self, b: bool) {
        if b {
            self.flags |= Self::MISC_HAS_LOCALVARIABLE_TABLE;
        }
    }

    #[inline]
    pub const fn has_miranda_methods(&self) -> bool {
        (self.flags & Self::MISC_HAS_MIRANDA_METHODS) != 0
    }
    #[inline]
    pub fn set_has_miranda_methods(&mut self, b: bool) {
        if b {
            self.flags |= Self::MISC_HAS_MIRANDA_METHODS;
        }
    }

    #[inline]
    pub const fn has_final_method(&self) -> bool {
        (self.flags & Self::MISC_HAS_FINAL_METHOD) != 0
    }
    #[inline]
    pub fn set_has_final_method(&mut self, b: bool) {
        if b {
            self.flags |= Self::MISC_HAS_FINAL_METHOD;
        }
    }

    // Atomic runtime status bit helpers
    #[inline]
    pub fn atomic_set_bits(&self, bits: u8) {
        self.status.fetch_or(bits, Ordering::SeqCst);
    }

    #[inline]
    pub fn atomic_clear_bits(&self, bits: u8) {
        self.status.fetch_and(!bits, Ordering::SeqCst);
    }

    #[inline]
    fn set_status_bit(&self, bit: u8, b: bool) {
        if b {
            self.atomic_set_bits(bit);
        } else {
            self.atomic_clear_bits(bit);
        }
    }

    #[inline]
    pub fn is_being_redefined(&self) -> bool {
        (self.status_raw() & Self::MISC_IS_BEING_REDEFINED) != 0
    }
    #[inline]
    pub fn set_is_being_redefined(&self, b: bool) {
        self.set_status_bit(Self::MISC_IS_BEING_REDEFINED, b);
    }

    #[inline]
    pub fn has_resolved_methods(&self) -> bool {
        (self.status_raw() & Self::MISC_HAS_RESOLVED_METHODS) != 0
    }
    #[inline]
    pub fn set_has_resolved_methods(&self, b: bool) {
        self.set_status_bit(Self::MISC_HAS_RESOLVED_METHODS, b);
    }

    #[inline]
    pub fn has_been_redefined(&self) -> bool {
        (self.status_raw() & Self::MISC_HAS_BEEN_REDEFINED) != 0
    }
    #[inline]
    pub fn set_has_been_redefined(&self, b: bool) {
        self.set_status_bit(Self::MISC_HAS_BEEN_REDEFINED, b);
    }

    #[inline]
    pub fn is_scratch_class(&self) -> bool {
        (self.status_raw() & Self::MISC_IS_SCRATCH_CLASS) != 0
    }
    #[inline]
    pub fn set_is_scratch_class(&self, b: bool) {
        self.set_status_bit(Self::MISC_IS_SCRATCH_CLASS, b);
    }

    #[inline]
    pub fn is_marked_dependent(&self) -> bool {
        (self.status_raw() & Self::MISC_IS_MARKED_DEPENDENT) != 0
    }
    #[inline]
    pub fn set_is_marked_dependent(&self, b: bool) {
        self.set_status_bit(Self::MISC_IS_MARKED_DEPENDENT, b);
    }

    #[inline]
    pub fn has_init_deps_processed(&self) -> bool {
        (self.status_raw() & Self::MISC_HAS_INIT_DEPS_PROCESSED) != 0
    }
    #[inline]
    pub fn set_has_init_deps_processed(&self, b: bool) {
        self.set_status_bit(Self::MISC_HAS_INIT_DEPS_PROCESSED, b);
    }
}

impl fmt::Display for InstanceKlassFlags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "InstanceKlassFlags(flags=0x{:04x}, status=0x{:02x})",
            self.flags,
            self.status_raw()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn instance_klass_flags_and_status() {
        let mut f = InstanceKlassFlags::new();
        assert!(f.defined_by_other_loaders());
        f.set_defined_by_boot_loader(true);
        assert!(f.defined_by_boot_loader());
        assert!(!f.defined_by_other_loaders());
        f.set_has_final_method(true);
        assert_eq!(
            f.flags_raw(),
            InstanceKlassFlags::MISC_DEFINED_BY_BOOT_LOADER
                | InstanceKlassFlags::MISC_HAS_FINAL_METHOD
        );

        f.set_is_being_redefined(true);
        f.set_has_init_deps_processed(true);
        assert!(f.is_being_redefined());
        assert!(f.has_init_deps_processed());
        f.set_is_being_redefined(false);
        assert!(!f.is_being_redefined());
        assert_eq!(f.status_raw(), InstanceKlassFlags::MISC_HAS_INIT_DEPS_PROCESSED);
    }
}
