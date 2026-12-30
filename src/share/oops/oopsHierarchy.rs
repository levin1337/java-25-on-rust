/*
 * Port of OpenJDK 25 HotSpot oopsHierarchy (share/oops/oopsHierarchy.hpp)
 *
 * Defines the OOP representation hierarchy, narrowOop, pointer casts,
 * and KlassKind / MetadataKind discriminators matching HotSpot 25.
 */

use super::oop::{Oop, OopDesc};

/// Compressed 32-bit object reference (`enum class narrowOop : uint32_t`).
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NarrowOop(pub u32);

impl NarrowOop {
    pub const NULL: Self = Self(0);

    #[inline]
    pub const fn new(raw: u32) -> Self {
        Self(raw)
    }

    #[inline]
    pub const fn raw(self) -> u32 {
        self.0
    }

    #[inline]
    pub const fn is_null(self) -> bool {
        self.0 == 0
    }

    #[inline]
    pub const fn p2i(self) -> isize {
        self.0 as isize
    }
}

impl From<u32> for NarrowOop {
    #[inline]
    fn from(v: u32) -> Self {
        Self(v)
    }
}

impl From<NarrowOop> for u32 {
    #[inline]
    fn from(v: NarrowOop) -> Self {
        v.0
    }
}

/// Raw pointer type representing either an `oop*` or a `narrowOop*`.
pub type OopOrNarrowOopStar = *mut core::ffi::c_void;

/// Raw pointer to an `OopDesc` (HotSpot `oop` when `CHECK_UNHANDLED_OOPS` is off).
pub type RawOop = *mut OopDesc;

/// Specialized typed oop wrappers mirroring HotSpot's `DEF_OOP` hierarchy:
/// `oop -> instanceOop -> stackChunkOop`, `oop -> arrayOop -> {objArrayOop, typeArrayOop}`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InstanceOopHandle(pub Oop);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StackChunkOopHandle(pub Oop);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArrayOopHandle(pub Oop);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ObjArrayOopHandle(pub Oop);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TypeArrayOopHandle(pub Oop);

impl InstanceOopHandle {
    #[inline]
    pub const fn as_oop(self) -> Oop {
        self.0
    }

    #[inline]
    pub fn is_null(self) -> bool {
        self.0.is_null()
    }
}

impl StackChunkOopHandle {
    #[inline]
    pub const fn as_oop(self) -> Oop {
        self.0
    }

    #[inline]
    pub fn is_null(self) -> bool {
        self.0.is_null()
    }
}

impl ArrayOopHandle {
    #[inline]
    pub const fn as_oop(self) -> Oop {
        self.0
    }

    #[inline]
    pub fn is_null(self) -> bool {
        self.0.is_null()
    }
}

impl ObjArrayOopHandle {
    #[inline]
    pub const fn as_oop(self) -> Oop {
        self.0
    }

    #[inline]
    pub fn is_null(self) -> bool {
        self.0.is_null()
    }
}

impl TypeArrayOopHandle {
    #[inline]
    pub const fn as_oop(self) -> Oop {
        self.0
    }

    #[inline]
    pub fn is_null(self) -> bool {
        self.0.is_null()
    }
}

/// Discriminator for the HotSpot 25 `Klass` hierarchy (`Klass::KlassKind`).
#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum KlassKind {
    InstanceKlassKind = 0,
    InstanceRefKlassKind = 1,
    InstanceMirrorKlassKind = 2,
    InstanceClassLoaderKlassKind = 3,
    InstanceStackChunkKlassKind = 4,
    TypeArrayKlassKind = 5,
    ObjArrayKlassKind = 6,
}

impl KlassKind {
    #[inline]
    pub const fn is_instance_klass(self) -> bool {
        matches!(
            self,
            Self::InstanceKlassKind
                | Self::InstanceRefKlassKind
                | Self::InstanceMirrorKlassKind
                | Self::InstanceClassLoaderKlassKind
                | Self::InstanceStackChunkKlassKind
        )
    }

    #[inline]
    pub const fn is_array_klass(self) -> bool {
        matches!(self, Self::TypeArrayKlassKind | Self::ObjArrayKlassKind)
    }
}

/// Converts a raw address into a `RawOop` (`cast_to_oop` in HotSpot).
#[inline]
pub const fn cast_to_oop(addr: usize) -> RawOop {
    addr as RawOop
}

/// Converts a `RawOop` into a raw integer address (`cast_from_oop` in HotSpot).
#[inline]
pub fn cast_from_oop(o: RawOop) -> usize {
    o as usize
}

/// Converts a `NarrowOop` to a signed pointer-sized integer (`p2i(narrowOop)`).
#[inline]
pub const fn p2i(o: NarrowOop) -> isize {
    o.p2i()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn narrow_oop_null_and_p2i() {
        assert!(NarrowOop::NULL.is_null());
        assert_eq!(p2i(NarrowOop::NULL), 0);
        let n = NarrowOop::new(0x1234);
        assert!(!n.is_null());
        assert_eq!(p2i(n), 0x1234);
    }

    #[test]
    fn klass_kind_classification() {
        assert!(KlassKind::InstanceKlassKind.is_instance_klass());
        assert!(KlassKind::InstanceMirrorKlassKind.is_instance_klass());
        assert!(KlassKind::InstanceStackChunkKlassKind.is_instance_klass());
        assert!(!KlassKind::ObjArrayKlassKind.is_instance_klass());
        assert!(KlassKind::ObjArrayKlassKind.is_array_klass());
        assert!(KlassKind::TypeArrayKlassKind.is_array_klass());
    }
}
