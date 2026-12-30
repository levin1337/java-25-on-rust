/*
 * Port of OpenJDK 25 HotSpot KlassFlags (share/oops/klassFlags.hpp, klassFlags.cpp)
 *
 * Parse-time JVM-internal flags stored on Klass (u1 / klass_flags_t).
 */

use std::fmt;

pub type KlassFlagsRaw = u8;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct KlassFlags {
    flags: KlassFlagsRaw,
}

impl KlassFlags {
    pub const MISC_IS_HIDDEN_CLASS: u8 = 1 << 0;
    pub const MISC_IS_VALUE_BASED_CLASS: u8 = 1 << 1;
    pub const MISC_HAS_FINALIZER: u8 = 1 << 2;
    pub const MISC_IS_CLONEABLE_FAST: u8 = 1 << 3;

    #[inline]
    pub const fn new() -> Self {
        Self { flags: 0 }
    }

    #[inline]
    pub const fn from_raw(flags: KlassFlagsRaw) -> Self {
        Self { flags }
    }

    #[inline]
    pub const fn value(self) -> KlassFlagsRaw {
        self.flags
    }

    #[inline]
    pub const fn is_hidden_class(self) -> bool {
        (self.flags & Self::MISC_IS_HIDDEN_CLASS) != 0
    }

    #[inline]
    pub fn set_is_hidden_class(&mut self, b: bool) {
        debug_assert!(!self.is_hidden_class(), "set once");
        if b {
            self.flags |= Self::MISC_IS_HIDDEN_CLASS;
        }
    }

    #[inline]
    pub const fn is_value_based_class(self) -> bool {
        (self.flags & Self::MISC_IS_VALUE_BASED_CLASS) != 0
    }

    #[inline]
    pub fn set_is_value_based_class(&mut self, b: bool) {
        debug_assert!(!self.is_value_based_class(), "set once");
        if b {
            self.flags |= Self::MISC_IS_VALUE_BASED_CLASS;
        }
    }

    #[inline]
    pub const fn has_finalizer(self) -> bool {
        (self.flags & Self::MISC_HAS_FINALIZER) != 0
    }

    #[inline]
    pub fn set_has_finalizer(&mut self, b: bool) {
        debug_assert!(!self.has_finalizer(), "set once");
        if b {
            self.flags |= Self::MISC_HAS_FINALIZER;
        }
    }

    #[inline]
    pub const fn is_cloneable_fast(self) -> bool {
        (self.flags & Self::MISC_IS_CLONEABLE_FAST) != 0
    }

    #[inline]
    pub fn set_is_cloneable_fast(&mut self, b: bool) {
        debug_assert!(!self.is_cloneable_fast(), "set once");
        if b {
            self.flags |= Self::MISC_IS_CLONEABLE_FAST;
        }
    }
}

impl fmt::Display for KlassFlags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut names = Vec::new();
        if self.is_hidden_class() {
            names.push("is_hidden_class");
        }
        if self.is_value_based_class() {
            names.push("is_value_based_class");
        }
        if self.has_finalizer() {
            names.push("has_finalizer");
        }
        if self.is_cloneable_fast() {
            names.push("is_cloneable_fast");
        }
        write!(f, "{}", names.join(" "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn klass_flags_bit_positions() {
        assert_eq!(KlassFlags::MISC_IS_HIDDEN_CLASS, 1 << 0);
        assert_eq!(KlassFlags::MISC_IS_VALUE_BASED_CLASS, 1 << 1);
        assert_eq!(KlassFlags::MISC_HAS_FINALIZER, 1 << 2);
        assert_eq!(KlassFlags::MISC_IS_CLONEABLE_FAST, 1 << 3);

        let mut kf = KlassFlags::new();
        assert_eq!(kf.value(), 0);
        kf.set_is_hidden_class(true);
        kf.set_has_finalizer(true);
        assert!(kf.is_hidden_class());
        assert!(!kf.is_value_based_class());
        assert!(kf.has_finalizer());
        assert!(!kf.is_cloneable_fast());
        assert_eq!(kf.value(), 0b0101);
    }
}
