/*
 * Port of OpenJDK 25 HotSpot TypeArrayKlass (share/oops/typeArrayKlass.hpp, typeArrayKlass.cpp)
 *
 * Specialized ArrayKlass descriptor for primitive arrays (`[Z`, `[B`, `[C`, `[S`, `[I`, `[J`, `[F`, `[D`).
 */

use super::arrayKlass::ArrayKlassDesc;
use super::objLayout::ObjLayoutMode;
use super::oopsHierarchy::KlassKind;
use super::symbol::Symbol;
use crate::share::utilities::accessFlags::AccessFlags;
use crate::share::utilities::globalDefinitions::{BYTES_PER_WORD, align_up};

/// JVM primitive array element types matching `T_BOOLEAN..T_LONG` (`BasicType` / `newarray` atype).
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PrimitiveArrayType {
    Boolean = 4,
    Char = 5,
    Float = 6,
    Double = 7,
    Byte = 8,
    Short = 9,
    Int = 10,
    Long = 11,
}

impl PrimitiveArrayType {
    pub fn from_atype(atype: u8) -> Option<Self> {
        match atype {
            4 => Some(Self::Boolean),
            5 => Some(Self::Char),
            6 => Some(Self::Float),
            7 => Some(Self::Double),
            8 => Some(Self::Byte),
            9 => Some(Self::Short),
            10 => Some(Self::Int),
            11 => Some(Self::Long),
            _ => None,
        }
    }

    #[inline]
    pub const fn element_size(self) -> usize {
        match self {
            Self::Boolean | Self::Byte => 1,
            Self::Char | Self::Short => 2,
            Self::Float | Self::Int => 4,
            Self::Double | Self::Long => 8,
        }
    }

    #[inline]
    pub const fn external_name(self) -> &'static str {
        match self {
            Self::Boolean => "[Z",
            Self::Char => "[C",
            Self::Float => "[F",
            Self::Double => "[D",
            Self::Byte => "[B",
            Self::Short => "[S",
            Self::Int => "[I",
            Self::Long => "[J",
        }
    }
}

/// Descriptor for a primitive array klass (`TypeArrayKlass` in HotSpot 25).
#[derive(Clone, Debug)]
pub struct TypeArrayKlass {
    pub base: ArrayKlassDesc,
    pub element_type: PrimitiveArrayType,
    pub max_length: i32,
}

impl TypeArrayKlass {
    pub const KIND: KlassKind = KlassKind::TypeArrayKlassKind;

    pub fn new(element_type: PrimitiveArrayType) -> Self {
        let ext = element_type.external_name();
        let elem_size = element_type.element_size();
        let base = ArrayKlassDesc::new(Symbol::from(ext), 1, ext, elem_size);
        let max_length = Self::compute_max_length(elem_size);
        Self {
            base,
            element_type,
            max_length,
        }
    }

    fn compute_max_length(elem_size: usize) -> i32 {
        // HotSpot arrayOopDesc::max_array_length: i32::MAX - header overhead
        let header_elements = (16 + elem_size - 1) / elem_size;
        i32::MAX - (header_elements as i32) - 2
    }

    #[inline]
    pub const fn kind(&self) -> KlassKind {
        Self::KIND
    }

    #[inline]
    pub fn name(&self) -> &Symbol {
        self.base.klass.name()
    }

    #[inline]
    pub const fn element_type(&self) -> PrimitiveArrayType {
        self.element_type
    }

    #[inline]
    pub const fn max_length(&self) -> i32 {
        self.max_length
    }

    #[inline]
    pub fn set_max_length(&mut self, max_length: i32) {
        self.max_length = max_length;
    }

    /// Primitive arrays are always `ACC_ABSTRACT | ACC_FINAL | ACC_PUBLIC`.
    #[inline]
    pub const fn compute_modifier_flags(&self) -> u16 {
        AccessFlags::JVM_ACC_ABSTRACT | AccessFlags::JVM_ACC_FINAL | AccessFlags::JVM_ACC_PUBLIC
    }

    pub fn oop_size_in_words(&self, length: usize, mode: ObjLayoutMode) -> usize {
        let es = self.element_type.element_size();
        let bytes = mode.array_allocation_size_in_bytes(length, es, es);
        bytes / BYTES_PER_WORD
    }

    #[inline]
    pub const fn header_size() -> usize {
        align_up(size_of::<Self>(), BYTES_PER_WORD) / BYTES_PER_WORD
    }

    #[inline]
    pub const fn internal_name(&self) -> &'static str {
        "{type array class}"
    }
}
