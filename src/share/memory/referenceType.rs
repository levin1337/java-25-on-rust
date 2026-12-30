/*
 * Port of OpenJDK 25 HotSpot ReferenceType (share/memory/referenceType.hpp)
 *
 * Distinguishes java/lang/ref/Reference subclasses during GC discovery
 * and reference processing.
 */

/// Reference strength classification (HotSpot `ReferenceType`).
#[repr(u8)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ReferenceType {
    /// Regular (non-Reference) class (`REF_NONE`).
    #[default]
    None = 0,
    /// Subclass of `java/lang/ref/SoftReference` (`REF_SOFT`).
    Soft = 1,
    /// Subclass of `java/lang/ref/WeakReference` (`REF_WEAK`).
    Weak = 2,
    /// Subclass of `java/lang/ref/FinalReference` (`REF_FINAL`).
    Final = 3,
    /// Subclass of `java/lang/ref/PhantomReference` (`REF_PHANTOM`).
    Phantom = 4,
}

impl ReferenceType {
    pub const REF_NONE: Self = Self::None;
    pub const REF_SOFT: Self = Self::Soft;
    pub const REF_WEAK: Self = Self::Weak;
    pub const REF_FINAL: Self = Self::Final;
    pub const REF_PHANTOM: Self = Self::Phantom;

    #[inline]
    pub const fn is_reference(self) -> bool {
        !matches!(self, Self::None)
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Soft => "Soft",
            Self::Weak => "Weak",
            Self::Final => "Final",
            Self::Phantom => "Phantom",
        }
    }

    /// Classify a JVM internal class name into its `ReferenceType`.
    pub fn from_class_name(name: &[u8]) -> Self {
        match name {
            b"java/lang/ref/SoftReference" => Self::Soft,
            b"java/lang/ref/WeakReference" => Self::Weak,
            b"java/lang/ref/FinalReference" | b"java/lang/ref/Finalizer" => Self::Final,
            b"java/lang/ref/PhantomReference" => Self::Phantom,
            _ => Self::None,
        }
    }
}
