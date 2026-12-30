/*
 * Port of OpenJDK 25 HotSpot MetaspaceClosure
 * (share/memory/metaspaceClosure.hpp / metaspaceClosure.cpp)
 *
 * Graph-traversal closure used by CDS/AOT archive dumping to walk all
 * reachable `MetaspaceObj` pointers, classify their writability (RW vs RO),
 * and avoid revisiting already-visited nodes (`UniqueMetaspaceClosure`).
 */

use std::collections::HashSet;

/// Archive region writability classification (HotSpot `MetaspaceClosure::Writability`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Writability {
    Writable,
    NotWritable,
    #[default]
    Default,
}

/// Type tag for a `MetaspaceObj` visited by `MetaspaceClosure`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MetaspaceObjType {
    ClassType,
    SymbolType,
    TypeArrayU1Type,
    TypeArrayU2Type,
    TypeArrayU4Type,
    TypeArrayU8Type,
    TypeArrayOtherType,
    MethodType,
    ConstMethodType,
    MethodDataType,
    ConstantPoolType,
    ConstantPoolCacheType,
    AnnotationsType,
    MethodCountersType,
    RecordComponentType,
    OtherType,
}

/// Reference descriptor for a `MetaspaceObj` field visited during closure traversal
/// (HotSpot `MetaspaceClosure::Ref`).
#[derive(Clone, Copy, Debug)]
pub struct MetaspaceRef {
    addr: *mut u8,
    size_bytes: usize,
    msotype: MetaspaceObjType,
    writability: Writability,
}

unsafe impl Send for MetaspaceRef {}

impl MetaspaceRef {
    pub const fn new(
        addr: *mut u8,
        size_bytes: usize,
        msotype: MetaspaceObjType,
        writability: Writability,
    ) -> Self {
        Self {
            addr,
            size_bytes,
            msotype,
            writability,
        }
    }

    #[inline]
    pub const fn addr(&self) -> *mut u8 {
        self.addr
    }

    #[inline]
    pub const fn size_bytes(&self) -> usize {
        self.size_bytes
    }

    #[inline]
    pub const fn msotype(&self) -> MetaspaceObjType {
        self.msotype
    }

    #[inline]
    pub const fn writability(&self) -> Writability {
        self.writability
    }

    #[inline]
    pub fn is_read_only_by_default(&self) -> bool {
        matches!(
            self.msotype,
            MetaspaceObjType::SymbolType
                | MetaspaceObjType::ConstMethodType
                | MetaspaceObjType::TypeArrayU1Type
                | MetaspaceObjType::TypeArrayU2Type
                | MetaspaceObjType::TypeArrayU4Type
                | MetaspaceObjType::TypeArrayU8Type
                | MetaspaceObjType::AnnotationsType
                | MetaspaceObjType::RecordComponentType
        )
    }
}

/// Visitor trait for traversing Metaspace object graphs (HotSpot `MetaspaceClosure`).
pub trait MetaspaceClosure {
    /// Called for each discovered `MetaspaceRef`. Returns `true` if its
    /// outgoing references should be recursively traversed.
    fn do_ref(&mut self, r: &MetaspaceRef, read_only: bool) -> bool;

    /// Pushes a reference for traversal.
    fn push(&mut self, r: MetaspaceRef) {
        if r.addr().is_null() {
            return;
        }
        let read_only = match r.writability() {
            Writability::Writable => false,
            Writability::NotWritable => true,
            Writability::Default => r.is_read_only_by_default(),
        };
        let _ = self.do_ref(&r, read_only);
    }

    /// Completes any deferred work queued during traversal.
    fn finish(&mut self) {}
}

/// `MetaspaceClosure` wrapper that guarantees each unique address is visited at most once
/// (HotSpot `UniqueMetaspaceClosure`).
pub struct UniqueMetaspaceClosure<F> {
    visited: HashSet<usize>,
    callback: F,
}

impl<F> UniqueMetaspaceClosure<F>
where
    F: FnMut(&MetaspaceRef, bool) -> bool,
{
    pub fn new(callback: F) -> Self {
        Self {
            visited: HashSet::new(),
            callback,
        }
    }

    pub fn visited_count(&self) -> usize {
        self.visited.len()
    }
}

impl<F> MetaspaceClosure for UniqueMetaspaceClosure<F>
where
    F: FnMut(&MetaspaceRef, bool) -> bool,
{
    fn do_ref(&mut self, r: &MetaspaceRef, read_only: bool) -> bool {
        let addr = r.addr() as usize;
        if addr == 0 || !self.visited.insert(addr) {
            return false;
        }
        (self.callback)(r, read_only)
    }
}
