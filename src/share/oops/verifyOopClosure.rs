/*
 * Port of OpenJDK 25 HotSpot VerifyOopClosure (share/oops/verifyOopClosure.hpp, .cpp)
 *
 * Oop-iteration closure used during heap verification (`Universe::verify`) to
 * validate wide (`Oop`) and compressed (`NarrowOop`) object references.
 */

use super::compressedOops::CompressedOops;
use super::oop::Oop;
use super::oopsHierarchy::NarrowOop;

/// Trait matching HotSpot `BasicOopIterateClosure` for visiting oop fields.
pub trait OopClosure {
    fn do_oop(&mut self, oop: Oop);
    fn do_narrow_oop(&mut self, narrow: NarrowOop, codec: &CompressedOops);
}

/// Verification closure that checks every visited oop / narrowOop for validity.
#[derive(Clone, Debug, Default)]
pub struct VerifyOopClosure {
    pub visited: usize,
    pub errors: Vec<String>,
    /// Optional heap address bounds `[heap_start, heap_end)` for raw address validation.
    pub heap_bounds: Option<(usize, usize)>,
}

impl VerifyOopClosure {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_heap_bounds(heap_start: usize, heap_end: usize) -> Self {
        Self {
            visited: 0,
            errors: Vec::new(),
            heap_bounds: Some((heap_start, heap_end)),
        }
    }

    #[inline]
    pub fn is_valid(&self) -> bool {
        self.errors.is_empty()
    }

    pub fn verify_raw_addr(&mut self, addr: usize) {
        self.visited += 1;
        if addr == 0 {
            return;
        }
        if let Some((start, end)) = self.heap_bounds {
            if addr < start || addr >= end {
                self.errors.push(format!(
                    "oop address 0x{addr:x} outside heap [0x{start:x}, 0x{end:x})"
                ));
            }
        }
    }
}

impl OopClosure for VerifyOopClosure {
    fn do_oop(&mut self, oop: Oop) {
        self.visited += 1;
        match oop {
            Oop::Null => {}
            Oop::Instance(id) | Oop::TypeArray(id) | Oop::ObjArray(id) => {
                if let Some((start, end)) = self.heap_bounds {
                    if id < start || id >= end {
                        self.errors.push(format!(
                            "oop handle {id} outside bounds [{start}, {end})"
                        ));
                    }
                }
            }
        }
    }

    fn do_narrow_oop(&mut self, narrow: NarrowOop, codec: &CompressedOops) {
        if narrow.is_null() {
            self.visited += 1;
            return;
        }
        let decoded = codec.decode(narrow.raw());
        self.verify_raw_addr(decoded);
    }
}
