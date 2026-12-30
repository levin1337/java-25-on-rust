/*
 * Port of OpenJDK 25 HotSpot ObjArrayKlass (share/oops/objArrayKlass.hpp, objArrayKlass.cpp)
 *
 * Specialized ArrayKlass descriptor for reference arrays (`[Ljava/lang/Object;`, `[[I`, etc.).
 */

use super::arrayKlass::ArrayKlassDesc;
use super::objLayout::ObjLayoutMode;
use super::oopsHierarchy::KlassKind;
use super::symbol::Symbol;
use crate::share::utilities::accessFlags::AccessFlags;
use crate::share::utilities::globalDefinitions::{BYTES_PER_WORD, align_up};

/// Descriptor for an object array klass (`ObjArrayKlass` in HotSpot 25).
#[derive(Clone, Debug)]
pub struct ObjArrayKlass {
    pub base: ArrayKlassDesc,
    pub element_klass_name: Symbol,
    pub bottom_klass_name: Symbol,
}

impl ObjArrayKlass {
    pub const KIND: KlassKind = KlassKind::ObjArrayKlassKind;

    pub fn new(
        name: Symbol,
        dimension: i32,
        element_klass_name: Symbol,
        bottom_klass_name: Symbol,
        mode: ObjLayoutMode,
    ) -> Self {
        let elem_size = mode.narrow_oop_size();
        let base = ArrayKlassDesc::new(
            name,
            dimension,
            element_klass_name.as_str(),
            elem_size,
        );
        Self {
            base,
            element_klass_name,
            bottom_klass_name,
        }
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
    pub fn dimension(&self) -> i32 {
        self.base.dimension()
    }

    #[inline]
    pub fn element_klass_name(&self) -> &Symbol {
        &self.element_klass_name
    }

    #[inline]
    pub fn bottom_klass_name(&self) -> &Symbol {
        &self.bottom_klass_name
    }

    #[inline]
    pub fn is_obj_array_klass(&self) -> bool {
        true
    }

    /// Computes JVM reflection modifier flags for an object array class:
    /// `ACC_ABSTRACT | ACC_FINAL` plus bottom-klass visibility (`PUBLIC`/`PROTECTED`/`PRIVATE`).
    pub fn compute_modifier_flags(&self, bottom_access_flags: AccessFlags) -> u16 {
        let vis_mask = AccessFlags::JVM_ACC_PUBLIC
            | AccessFlags::JVM_ACC_PRIVATE
            | AccessFlags::JVM_ACC_PROTECTED;
        (bottom_access_flags.flags & vis_mask)
            | AccessFlags::JVM_ACC_ABSTRACT
            | AccessFlags::JVM_ACC_FINAL
    }

    /// Computes the heap object size in words for an object array of `length` elements.
    pub fn oop_size_in_words(&self, length: usize, mode: ObjLayoutMode) -> usize {
        let elem_size = mode.narrow_oop_size();
        let bytes = mode.array_allocation_size_in_bytes(length, elem_size, elem_size);
        bytes / BYTES_PER_WORD
    }

    /// Header size in heap words (`ObjArrayKlass::header_size()`).
    #[inline]
    pub const fn header_size() -> usize {
        align_up(size_of::<Self>(), BYTES_PER_WORD) / BYTES_PER_WORD
    }

    #[inline]
    pub const fn internal_name(&self) -> &'static str {
        "{obj array class}"
    }
}
