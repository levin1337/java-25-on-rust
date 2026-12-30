/*
 * Port of OpenJDK 25 HotSpot GC & metadata iteration closures
 * (share/memory/iterator.hpp / iterator.cpp / iterator.inline.hpp)
 *
 * Defines Closure, OopClosure, OopIterateClosure, KlassClosure, CLDClosure,
 * MetadataClosure, CodeBlobClosure, NMethodClosure, ObjectClosure, and
 * BoolObjectClosure.
 */

/// Narrow (compressed) oop representation (32-bit).
pub type NarrowOop = u32;

/// Opaque raw oop pointer used by low-level GC closures.
pub type OopPtr = *mut u8;

/// Opaque raw Klass pointer.
pub type KlassPtr = *mut u8;

/// Opaque raw ClassLoaderData pointer.
pub type CldPtr = *mut u8;

/// Opaque raw Metadata pointer.
pub type MetadataPtr = *mut u8;

/// Opaque raw CodeBlob / nmethod pointer.
pub type CodeBlobPtr = *mut u8;

/// Base marker trait for all HotSpot closures (HotSpot `Closure`).
pub trait Closure {}

/// Closure applied to every oop / narrowOop reference visited during GC
/// (HotSpot `OopClosure`).
pub trait OopClosure: Closure {
    fn do_oop(&mut self, p: &mut OopPtr);
    fn do_narrow_oop(&mut self, p: &mut NarrowOop) {
        let _ = p;
    }
}

/// Metadata iteration modes for `OopIterateClosure` (HotSpot `OopIterateClosure::MetadataMode`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MetadataMode {
    #[default]
    DoNotVisit,
    VisitMetadata,
}

/// Extended `OopClosure` capable of visiting Klasses and ClassLoaderData
/// attached to scanned objects (HotSpot `OopIterateClosure`).
pub trait OopIterateClosure: OopClosure {
    fn do_metadata(&self) -> bool {
        false
    }

    fn do_klass(&mut self, _k: KlassPtr) {}

    fn do_cld(&mut self, _cld: CldPtr) {}
}

/// Closure over `Klass` instances (HotSpot `KlassClosure`).
pub trait KlassClosure: Closure {
    fn do_klass(&mut self, k: KlassPtr);
}

/// Closure over `ClassLoaderData` instances (HotSpot `CLDClosure`).
pub trait CLDClosure: Closure {
    fn do_cld(&mut self, cld: CldPtr);
}

/// Closure over `Metadata` instances (HotSpot `MetadataClosure`).
pub trait MetadataClosure: Closure {
    fn do_metadata(&mut self, md: MetadataPtr);
}

/// Closure over `CodeBlob`s in the CodeCache (HotSpot `CodeBlobClosure`).
pub trait CodeBlobClosure: Closure {
    fn do_code_blob(&mut self, cb: CodeBlobPtr);
}

/// Closure over compiled `nmethod`s (HotSpot `NMethodClosure`).
pub trait NMethodClosure: Closure {
    fn do_nmethod(&mut self, nm: CodeBlobPtr);
}

/// Closure over heap objects (HotSpot `ObjectClosure`).
pub trait ObjectClosure: Closure {
    fn do_object(&mut self, obj: OopPtr);
}

/// Predicate closure over heap objects (HotSpot `BoolObjectClosure`).
pub trait BoolObjectClosure: Closure {
    fn do_object_b(&mut self, obj: OopPtr) -> bool;
}

/// `BoolObjectClosure` that always returns `true` (HotSpot `AlwaysTrueClosure`).
#[derive(Default, Debug, Clone, Copy)]
pub struct AlwaysTrueClosure;

impl Closure for AlwaysTrueClosure {}
impl BoolObjectClosure for AlwaysTrueClosure {
    #[inline]
    fn do_object_b(&mut self, _obj: OopPtr) -> bool {
        true
    }
}

/// `BoolObjectClosure` that always returns `false` (HotSpot `AlwaysFalseClosure`).
#[derive(Default, Debug, Clone, Copy)]
pub struct AlwaysFalseClosure;

impl Closure for AlwaysFalseClosure {}
impl BoolObjectClosure for AlwaysFalseClosure {
    #[inline]
    fn do_object_b(&mut self, _obj: OopPtr) -> bool {
        false
    }
}

/// Closure for iterating over fields of a class (HotSpot `FieldClosure`).
pub trait FieldClosure: Closure {
    fn do_field(&mut self, name: &str, offset: usize, is_oop: bool);
}

/// Closure for iterating over set bits in a bitmap (HotSpot `BitMapClosure`).
pub trait BitMapClosure: Closure {
    /// Returns `true` to continue iteration, `false` to stop early.
    fn do_bit(&mut self, offset: usize) -> bool;
}

/// Helper namespace mirroring HotSpot `Devirtualizer` static dispatch helpers.
pub struct Devirtualizer;

impl Devirtualizer {
    #[inline]
    pub fn do_oop<T: OopClosure>(closure: &mut T, p: &mut OopPtr) {
        closure.do_oop(p);
    }

    #[inline]
    pub fn do_narrow_oop<T: OopClosure>(closure: &mut T, p: &mut NarrowOop) {
        closure.do_narrow_oop(p);
    }

    #[inline]
    pub fn do_klass<T: OopIterateClosure>(closure: &mut T, k: KlassPtr) {
        closure.do_klass(k);
    }

    #[inline]
    pub fn do_cld<T: OopIterateClosure>(closure: &mut T, cld: CldPtr) {
        closure.do_cld(cld);
    }

    #[inline]
    pub fn do_metadata<T: OopIterateClosure>(closure: &T) -> bool {
        closure.do_metadata()
    }
}
