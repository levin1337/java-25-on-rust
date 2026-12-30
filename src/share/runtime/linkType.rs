/*
 * Port of OpenJDK 25 HotSpot LinkType (share/runtime/linkType.hpp)
 *
 * Classifies JVM symbolic reference linkage kinds used by `LinkResolver`,
 * `SharedRuntime`, and inline-cache resolution (direct, static, special,
 * virtual, interface, dynamic, and field linkage).
 */

/// Kind of symbolic call-site or member linkage (`LinkType`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LinkType {
    /// Direct non-virtual call (`invokestatic` / private / final devirtualized).
    Direct = 0,
    /// Virtual dispatch through vtable (`invokevirtual`).
    Virtual = 1,
    /// Interface dispatch through itable (`invokeinterface`).
    Interface = 2,
    /// Special dispatch (`invokespecial`: `<init>`, `super`, private).
    Special = 3,
    /// Static member access (`invokestatic`, `getstatic`, `putstatic`).
    Static = 4,
    /// Signature-polymorphic / `invokedynamic` call site linkage.
    Dynamic = 5,
    /// Instance field access (`getfield`, `putfield`).
    Field = 6,
}

impl LinkType {
    #[inline]
    pub const fn is_virtual_dispatch(self) -> bool {
        matches!(self, Self::Virtual | Self::Interface)
    }

    #[inline]
    pub const fn is_direct(self) -> bool {
        matches!(self, Self::Direct | Self::Special | Self::Static)
    }

    #[inline]
    pub const fn is_dynamic(self) -> bool {
        matches!(self, Self::Dynamic)
    }

    #[inline]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Direct => "direct",
            Self::Virtual => "virtual",
            Self::Interface => "interface",
            Self::Special => "special",
            Self::Static => "static",
            Self::Dynamic => "dynamic",
            Self::Field => "field",
        }
    }
}
