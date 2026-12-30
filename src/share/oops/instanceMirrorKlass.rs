/*
 * Port of OpenJDK 25 HotSpot InstanceMirrorKlass
 * (share/oops/instanceMirrorKlass.hpp, instanceMirrorKlass.cpp)
 *
 * Specialized InstanceKlass descriptor for `java.lang.Class` mirror instances,
 * which carry variable-sized static fields appended after the fixed Class fields.
 */

use super::klass::Klass;
use super::oopsHierarchy::KlassKind;
use super::symbol::Symbol;
use crate::share::utilities::accessFlags::AccessFlags;
use crate::share::utilities::globalDefinitions::{BYTES_PER_WORD, align_up};
use std::sync::atomic::{AtomicUsize, Ordering};

static OFFSET_OF_STATIC_FIELDS: AtomicUsize = AtomicUsize::new(0);

#[derive(Clone, Debug)]
pub struct InstanceMirrorKlass {
    pub klass: Klass,
    /// Fixed instance size of `java.lang.Class` itself (in bytes), before static fields.
    pub fixed_instance_size_bytes: usize,
}

impl InstanceMirrorKlass {
    pub const KIND: KlassKind = KlassKind::InstanceMirrorKlassKind;

    pub fn new(fixed_instance_size_bytes: usize) -> Self {
        let mut flags = AccessFlags::empty();
        flags.flags = AccessFlags::JVM_ACC_PUBLIC | AccessFlags::JVM_ACC_FINAL;
        Self {
            klass: Klass::new(Symbol::from("java/lang/Class"), flags),
            fixed_instance_size_bytes,
        }
    }

    #[inline]
    pub const fn kind(&self) -> KlassKind {
        Self::KIND
    }

    /// Caches the byte offset where static fields begin inside `java.lang.Class` mirrors.
    pub fn init_offset_of_static_fields(offset_bytes: usize) {
        OFFSET_OF_STATIC_FIELDS.store(offset_bytes, Ordering::Release);
    }

    #[inline]
    pub fn offset_of_static_fields() -> usize {
        OFFSET_OF_STATIC_FIELDS.load(Ordering::Acquire)
    }

    /// Starting address of the static fields block within a mirror object at `mirror_addr`.
    #[inline]
    pub fn start_of_static_fields(mirror_addr: usize) -> usize {
        mirror_addr.saturating_add(Self::offset_of_static_fields())
    }

    /// Computes total mirror object size in heap words for a class with `static_field_size_bytes`.
    pub fn instance_size_in_words(&self, static_field_size_bytes: usize) -> usize {
        let base = Self::offset_of_static_fields().max(self.fixed_instance_size_bytes);
        let total = align_up(base + static_field_size_bytes, BYTES_PER_WORD);
        total / BYTES_PER_WORD
    }

    #[inline]
    pub const fn internal_name(&self) -> &'static str {
        "{instance mirror class}"
    }
}
