/*
 * Port of OpenJDK 25 HotSpot ciFlags
 * (share/ci/ciFlags.hpp / ciFlags.cpp)
 */

/// Access flags wrapper for CI classes, methods, and fields (`ciFlags`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct CiFlags(pub u32);

impl CiFlags {
    pub const ACC_PUBLIC: u32 = 0x0001;
    pub const ACC_PRIVATE: u32 = 0x0002;
    pub const ACC_PROTECTED: u32 = 0x0004;
    pub const ACC_STATIC: u32 = 0x0008;
    pub const ACC_FINAL: u32 = 0x0010;
    pub const ACC_SYNCHRONIZED: u32 = 0x0020;
    pub const ACC_VOLATILE: u32 = 0x0040;
    pub const ACC_TRANSIENT: u32 = 0x0080;
    pub const ACC_NATIVE: u32 = 0x0100;
    pub const ACC_INTERFACE: u32 = 0x0200;
    pub const ACC_ABSTRACT: u32 = 0x0400;
    pub const ACC_SYNTHETIC: u32 = 0x1000;

    #[inline]
    pub const fn new(flags: u32) -> Self {
        Self(flags)
    }

    #[inline]
    pub const fn as_int(self) -> u32 {
        self.0
    }

    #[inline]
    pub const fn is_public(self) -> bool {
        (self.0 & Self::ACC_PUBLIC) != 0
    }

    #[inline]
    pub const fn is_private(self) -> bool {
        (self.0 & Self::ACC_PRIVATE) != 0
    }

    #[inline]
    pub const fn is_protected(self) -> bool {
        (self.0 & Self::ACC_PROTECTED) != 0
    }

    #[inline]
    pub const fn is_static(self) -> bool {
        (self.0 & Self::ACC_STATIC) != 0
    }

    #[inline]
    pub const fn is_final(self) -> bool {
        (self.0 & Self::ACC_FINAL) != 0
    }

    #[inline]
    pub const fn is_synchronized(self) -> bool {
        (self.0 & Self::ACC_SYNCHRONIZED) != 0
    }

    #[inline]
    pub const fn is_volatile(self) -> bool {
        (self.0 & Self::ACC_VOLATILE) != 0
    }

    #[inline]
    pub const fn is_native(self) -> bool {
        (self.0 & Self::ACC_NATIVE) != 0
    }

    #[inline]
    pub const fn is_interface(self) -> bool {
        (self.0 & Self::ACC_INTERFACE) != 0
    }

    #[inline]
    pub const fn is_abstract(self) -> bool {
        (self.0 & Self::ACC_ABSTRACT) != 0
    }

    #[inline]
    pub const fn is_synthetic(self) -> bool {
        (self.0 & Self::ACC_SYNTHETIC) != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ci_flags_predicates() {
        let f = CiFlags::new(CiFlags::ACC_PUBLIC | CiFlags::ACC_STATIC | CiFlags::ACC_FINAL);
        assert!(f.is_public() && f.is_static() && f.is_final());
        assert!(!f.is_private() && !f.is_native());
    }
}
