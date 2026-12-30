/*
 * Port of OpenJDK 25 HotSpot InstanceRefKlass
 * (share/oops/instanceRefKlass.hpp, instanceRefKlass.cpp)
 *
 * Specialized InstanceKlass descriptor for subclasses of `java.lang.ref.Reference`
 * (SoftReference, WeakReference, FinalReference, PhantomReference) requiring GC
 * reference discovery and notification processing.
 */

use super::klass::Klass;
use super::oopsHierarchy::KlassKind;
use super::symbol::Symbol;
use crate::share::utilities::accessFlags::AccessFlags;

/// Reference strength classification (`ReferenceType` in HotSpot `gc/shared/referenceType.hpp`).
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ReferenceType {
    None = 0,
    Other = 1,
    Soft = 2,
    Weak = 3,
    Final = 4,
    Phantom = 5,
}

impl ReferenceType {
    pub fn from_class_name(name: &str) -> Self {
        match name {
            "java/lang/ref/SoftReference" => Self::Soft,
            "java/lang/ref/WeakReference" => Self::Weak,
            "java/lang/ref/FinalReference" | "java/lang/ref/Finalizer" => Self::Final,
            "java/lang/ref/PhantomReference" => Self::Phantom,
            "java/lang/ref/Reference" => Self::Other,
            _ => Self::None,
        }
    }
}

/// Specialized descriptor for `java.lang.ref.Reference` subclasses (`InstanceRefKlass`).
#[derive(Clone, Debug)]
pub struct InstanceRefKlass {
    pub klass: Klass,
    pub reference_type: ReferenceType,
    pub referent_offset: usize,
    pub discovered_offset: usize,
    pub next_offset: usize,
}

impl InstanceRefKlass {
    pub const KIND: KlassKind = KlassKind::InstanceRefKlassKind;

    pub fn new(
        name: Symbol,
        access_flags: AccessFlags,
        reference_type: ReferenceType,
        referent_offset: usize,
        discovered_offset: usize,
        next_offset: usize,
    ) -> Self {
        Self {
            klass: Klass::new(name, access_flags),
            reference_type,
            referent_offset,
            discovered_offset,
            next_offset,
        }
    }

    #[inline]
    pub const fn kind(&self) -> KlassKind {
        Self::KIND
    }

    #[inline]
    pub const fn reference_type(&self) -> ReferenceType {
        self.reference_type
    }

    #[inline]
    pub const fn referent_offset(&self) -> usize {
        self.referent_offset
    }

    #[inline]
    pub const fn discovered_offset(&self) -> usize {
        self.discovered_offset
    }

    #[inline]
    pub const fn next_offset(&self) -> usize {
        self.next_offset
    }

    #[inline]
    pub const fn internal_name(&self) -> &'static str {
        "{instance reference class}"
    }
}
