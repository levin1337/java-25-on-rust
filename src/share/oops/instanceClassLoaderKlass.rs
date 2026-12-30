/*
 * Port of OpenJDK 25 HotSpot InstanceClassLoaderKlass
 * (share/oops/instanceClassLoaderKlass.hpp, instanceClassLoaderKlass.cpp)
 *
 * Specialized InstanceKlass descriptor for `java.lang.ClassLoader` and its subclasses,
 * enabling GC traversal of the associated `ClassLoaderData` (CLD) dependency graph.
 */

use super::klass::Klass;
use super::oopsHierarchy::KlassKind;
use super::symbol::Symbol;
use crate::share::utilities::accessFlags::AccessFlags;

#[derive(Clone, Debug)]
pub struct InstanceClassLoaderKlass {
    pub klass: Klass,
    /// Optional byte offset of the VM-injected `loader_data` field in `java.lang.ClassLoader`.
    pub loader_data_offset: usize,
}

impl InstanceClassLoaderKlass {
    pub const KIND: KlassKind = KlassKind::InstanceClassLoaderKlassKind;

    pub fn new(name: Symbol, access_flags: AccessFlags, loader_data_offset: usize) -> Self {
        Self {
            klass: Klass::new(name, access_flags),
            loader_data_offset,
        }
    }

    #[inline]
    pub const fn kind(&self) -> KlassKind {
        Self::KIND
    }

    #[inline]
    pub fn name(&self) -> &Symbol {
        self.klass.name()
    }

    #[inline]
    pub const fn loader_data_offset(&self) -> usize {
        self.loader_data_offset
    }

    #[inline]
    pub const fn internal_name(&self) -> &'static str {
        "{instance class loader class}"
    }
}
