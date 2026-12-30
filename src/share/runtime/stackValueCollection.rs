/*
 * Port of OpenJDK 25 HotSpot StackValueCollection
 * (share/runtime/stackValueCollection.hpp / stackValueCollection.cpp)
 *
 * Indexed collection of `StackValue` slots representing a Java frame's local
 * variable table or operand expression stack, with typed multi-slot (long /
 * double) accessors.
 */

use super::handles::Handle;
use super::stackValue::StackValue;

/// HotSpot `StackValueCollection` — ordered list of `StackValue` slots.
#[derive(Debug, Clone, Default)]
pub struct StackValueCollection {
    values: Vec<StackValue>,
}

impl StackValueCollection {
    pub fn new() -> Self {
        Self { values: Vec::new() }
    }

    pub fn with_capacity(length: usize) -> Self {
        Self {
            values: Vec::with_capacity(length),
        }
    }

    #[inline]
    pub fn add(&mut self, val: StackValue) {
        self.values.push(val);
    }

    #[inline]
    pub fn size(&self) -> usize {
        self.values.len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    #[inline]
    pub fn at(&self, slot: usize) -> &StackValue {
        &self.values[slot]
    }

    #[inline]
    pub fn at_mut(&mut self, slot: usize) -> &mut StackValue {
        &mut self.values[slot]
    }

    #[inline]
    pub fn as_slice(&self) -> &[StackValue] {
        &self.values
    }

    // Typed get routines (matching HotSpot StackValueCollection::*_at)

    pub fn int_at(&self, slot: usize) -> i32 {
        self.values[slot].get_jint()
    }

    pub fn long_at(&self, slot: usize) -> i64 {
        // HotSpot 64-bit stores full 64-bit value in slot+1 or split across two 32-bit slots.
        // Here we store low 32 bits in `slot` and high 32 bits in `slot + 1`.
        let lo = self.values[slot].get_jint() as u32 as u64;
        let hi = self.values[slot + 1].get_jint() as u32 as u64;
        ((hi << 32) | lo) as i64
    }

    pub fn float_at(&self, slot: usize) -> f32 {
        f32::from_bits(self.int_at(slot) as u32)
    }

    pub fn double_at(&self, slot: usize) -> f64 {
        f64::from_bits(self.long_at(slot) as u64)
    }

    pub fn obj_at(&self, slot: usize) -> Handle {
        self.values[slot].get_obj()
    }

    // Typed set routines

    pub fn set_int_at(&mut self, slot: usize, value: i32) {
        self.values[slot] = StackValue::from_jint(value);
    }

    pub fn set_long_at(&mut self, slot: usize, value: i64) {
        let bits = value as u64;
        self.values[slot] = StackValue::from_jint(bits as u32 as i32);
        self.values[slot + 1] = StackValue::from_jint((bits >> 32) as u32 as i32);
    }

    pub fn set_float_at(&mut self, slot: usize, value: f32) {
        self.set_int_at(slot, value.to_bits() as i32);
    }

    pub fn set_double_at(&mut self, slot: usize, value: f64) {
        self.set_long_at(slot, value.to_bits() as i64);
    }

    pub fn set_obj_at(&mut self, slot: usize, value: Handle) {
        self.values[slot] = StackValue::from_handle(value, false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::share::oops::oop::Oop;

    #[test]
    fn test_collection_typed_accessors() {
        let mut col = StackValueCollection::with_capacity(6);
        for _ in 0..6 {
            col.add(StackValue::conflict());
        }
        col.set_int_at(0, 12345);
        col.set_long_at(1, 0x1122_3344_5566_7788_i64);
        col.set_double_at(3, 3.141592653589793);
        col.set_obj_at(5, Handle::new(Oop::Instance(0x9000)));

        assert_eq!(col.int_at(0), 12345);
        assert_eq!(col.long_at(1), 0x1122_3344_5566_7788_i64);
        assert_eq!(col.double_at(3), 3.141592653589793);
        assert_eq!(col.obj_at(5).resolve(), Oop::Instance(0x9000));
    }
}
