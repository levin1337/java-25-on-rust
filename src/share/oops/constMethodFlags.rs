/*
 * Port of OpenJDK 25 HotSpot ConstMethodFlags (share/oops/constMethodFlags.hpp)
 *
 * Parse-time immutable JVM-internal flags associated with a ConstMethod (u4 _flags).
 */

use std::fmt;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ConstMethodFlags {
    flags: u32,
}

impl ConstMethodFlags {
    pub const MISC_HAS_LINENUMBER_TABLE: u32 = 1 << 0;
    pub const MISC_HAS_CHECKED_EXCEPTIONS: u32 = 1 << 1;
    pub const MISC_HAS_LOCALVARIABLE_TABLE: u32 = 1 << 2;
    pub const MISC_HAS_EXCEPTION_TABLE: u32 = 1 << 3;
    pub const MISC_HAS_GENERIC_SIGNATURE: u32 = 1 << 4;
    pub const MISC_HAS_METHOD_PARAMETERS: u32 = 1 << 5;
    pub const MISC_IS_OVERPASS: u32 = 1 << 6;
    pub const MISC_HAS_METHOD_ANNOTATIONS: u32 = 1 << 7;
    pub const MISC_HAS_PARAMETER_ANNOTATIONS: u32 = 1 << 8;
    pub const MISC_HAS_TYPE_ANNOTATIONS: u32 = 1 << 9;
    pub const MISC_HAS_DEFAULT_ANNOTATIONS: u32 = 1 << 10;
    pub const MISC_CALLER_SENSITIVE: u32 = 1 << 11;
    pub const MISC_IS_HIDDEN: u32 = 1 << 12;
    pub const MISC_HAS_INJECTED_PROFILE: u32 = 1 << 13;
    pub const MISC_INTRINSIC_CANDIDATE: u32 = 1 << 14;
    pub const MISC_RESERVED_STACK_ACCESS: u32 = 1 << 15;
    pub const MISC_IS_SCOPED: u32 = 1 << 16;
    pub const MISC_CHANGES_CURRENT_THREAD: u32 = 1 << 17;
    pub const MISC_JVMTI_MOUNT_TRANSITION: u32 = 1 << 18;
    pub const MISC_DEPRECATED: u32 = 1 << 19;
    pub const MISC_DEPRECATED_FOR_REMOVAL: u32 = 1 << 20;
    pub const MISC_JVMTI_HIDE_EVENTS: u32 = 1 << 21;

    #[inline]
    pub const fn new() -> Self {
        Self { flags: 0 }
    }

    #[inline]
    pub const fn from_raw(flags: u32) -> Self {
        Self { flags }
    }

    #[inline]
    pub const fn as_int(self) -> u32 {
        self.flags
    }

    pub const fn has_linenumber_table(self) -> bool { (self.flags & Self::MISC_HAS_LINENUMBER_TABLE) != 0 }
    pub fn set_has_linenumber_table(&mut self) { self.flags |= Self::MISC_HAS_LINENUMBER_TABLE; }

    pub const fn has_checked_exceptions(self) -> bool { (self.flags & Self::MISC_HAS_CHECKED_EXCEPTIONS) != 0 }
    pub fn set_has_checked_exceptions(&mut self) { self.flags |= Self::MISC_HAS_CHECKED_EXCEPTIONS; }

    pub const fn has_localvariable_table(self) -> bool { (self.flags & Self::MISC_HAS_LOCALVARIABLE_TABLE) != 0 }
    pub fn set_has_localvariable_table(&mut self) { self.flags |= Self::MISC_HAS_LOCALVARIABLE_TABLE; }

    pub const fn has_exception_table(self) -> bool { (self.flags & Self::MISC_HAS_EXCEPTION_TABLE) != 0 }
    pub fn set_has_exception_table(&mut self) { self.flags |= Self::MISC_HAS_EXCEPTION_TABLE; }

    pub const fn has_generic_signature(self) -> bool { (self.flags & Self::MISC_HAS_GENERIC_SIGNATURE) != 0 }
    pub fn set_has_generic_signature(&mut self) { self.flags |= Self::MISC_HAS_GENERIC_SIGNATURE; }

    pub const fn has_method_parameters(self) -> bool { (self.flags & Self::MISC_HAS_METHOD_PARAMETERS) != 0 }
    pub fn set_has_method_parameters(&mut self) { self.flags |= Self::MISC_HAS_METHOD_PARAMETERS; }

    pub const fn is_overpass(self) -> bool { (self.flags & Self::MISC_IS_OVERPASS) != 0 }
    pub fn set_is_overpass(&mut self) { self.flags |= Self::MISC_IS_OVERPASS; }

    pub const fn has_method_annotations(self) -> bool { (self.flags & Self::MISC_HAS_METHOD_ANNOTATIONS) != 0 }
    pub fn set_has_method_annotations(&mut self) { self.flags |= Self::MISC_HAS_METHOD_ANNOTATIONS; }

    pub const fn has_parameter_annotations(self) -> bool { (self.flags & Self::MISC_HAS_PARAMETER_ANNOTATIONS) != 0 }
    pub fn set_has_parameter_annotations(&mut self) { self.flags |= Self::MISC_HAS_PARAMETER_ANNOTATIONS; }

    pub const fn has_type_annotations(self) -> bool { (self.flags & Self::MISC_HAS_TYPE_ANNOTATIONS) != 0 }
    pub fn set_has_type_annotations(&mut self) { self.flags |= Self::MISC_HAS_TYPE_ANNOTATIONS; }

    pub const fn has_default_annotations(self) -> bool { (self.flags & Self::MISC_HAS_DEFAULT_ANNOTATIONS) != 0 }
    pub fn set_has_default_annotations(&mut self) { self.flags |= Self::MISC_HAS_DEFAULT_ANNOTATIONS; }

    pub const fn caller_sensitive(self) -> bool { (self.flags & Self::MISC_CALLER_SENSITIVE) != 0 }
    pub fn set_caller_sensitive(&mut self) { self.flags |= Self::MISC_CALLER_SENSITIVE; }

    pub const fn is_hidden(self) -> bool { (self.flags & Self::MISC_IS_HIDDEN) != 0 }
    pub fn set_is_hidden(&mut self) { self.flags |= Self::MISC_IS_HIDDEN; }

    pub const fn has_injected_profile(self) -> bool { (self.flags & Self::MISC_HAS_INJECTED_PROFILE) != 0 }
    pub fn set_has_injected_profile(&mut self) { self.flags |= Self::MISC_HAS_INJECTED_PROFILE; }

    pub const fn intrinsic_candidate(self) -> bool { (self.flags & Self::MISC_INTRINSIC_CANDIDATE) != 0 }
    pub fn set_intrinsic_candidate(&mut self) { self.flags |= Self::MISC_INTRINSIC_CANDIDATE; }

    pub const fn reserved_stack_access(self) -> bool { (self.flags & Self::MISC_RESERVED_STACK_ACCESS) != 0 }
    pub fn set_reserved_stack_access(&mut self) { self.flags |= Self::MISC_RESERVED_STACK_ACCESS; }

    pub const fn is_scoped(self) -> bool { (self.flags & Self::MISC_IS_SCOPED) != 0 }
    pub fn set_is_scoped(&mut self) { self.flags |= Self::MISC_IS_SCOPED; }

    pub const fn changes_current_thread(self) -> bool { (self.flags & Self::MISC_CHANGES_CURRENT_THREAD) != 0 }
    pub fn set_changes_current_thread(&mut self) { self.flags |= Self::MISC_CHANGES_CURRENT_THREAD; }

    pub const fn jvmti_mount_transition(self) -> bool { (self.flags & Self::MISC_JVMTI_MOUNT_TRANSITION) != 0 }
    pub fn set_jvmti_mount_transition(&mut self) { self.flags |= Self::MISC_JVMTI_MOUNT_TRANSITION; }

    pub const fn deprecated(self) -> bool { (self.flags & Self::MISC_DEPRECATED) != 0 }
    pub fn set_deprecated(&mut self) { self.flags |= Self::MISC_DEPRECATED; }

    pub const fn deprecated_for_removal(self) -> bool { (self.flags & Self::MISC_DEPRECATED_FOR_REMOVAL) != 0 }
    pub fn set_deprecated_for_removal(&mut self) { self.flags |= Self::MISC_DEPRECATED_FOR_REMOVAL; }

    pub const fn jvmti_hide_events(self) -> bool { (self.flags & Self::MISC_JVMTI_HIDE_EVENTS) != 0 }
    pub fn set_jvmti_hide_events(&mut self) { self.flags |= Self::MISC_JVMTI_HIDE_EVENTS; }
}

impl fmt::Display for ConstMethodFlags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ConstMethodFlags(0x{:08x})", self.flags)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn const_method_flags_exact_bits() {
        let mut cmf = ConstMethodFlags::new();
        cmf.set_has_linenumber_table();
        cmf.set_caller_sensitive();
        cmf.set_jvmti_hide_events();
        assert!(cmf.has_linenumber_table());
        assert!(cmf.caller_sensitive());
        assert!(cmf.jvmti_hide_events());
        assert!(!cmf.is_scoped());
        assert_eq!(cmf.as_int(), (1 << 0) | (1 << 11) | (1 << 21));
    }
}
