/*
 * Port of OpenJDK 25 HotSpot StackValue (share/runtime/stackValue.hpp / stackValue.cpp)
 *
 * Represents a single Java operand stack or local variable slot recovered from
 * an interpreted or compiled frame during stack walking or deoptimization.
 */

use super::handles::Handle;
use crate::share::oops::oop::Oop;

/// Slot basic type classification mirroring HotSpot `BasicType` values used by `StackValue`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum StackValueType {
    /// 32-bit integer / float / half-long / half-double slot (`T_INT`).
    Int = 10,
    /// Java object reference slot (`T_OBJECT`).
    Object = 12,
    /// Uninitialized / dead / conflicting slot (`T_CONFLICT`).
    Conflict = 16,
}

/// HotSpot `StackValue` — one Java stack or local slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StackValue {
    ty: StackValueType,
    integer_value: isize,
    handle_value: Handle,
}

impl StackValue {
    /// Creates a conflict (dead/uninitialized) `StackValue` (`StackValue()`).
    #[inline]
    pub fn conflict() -> Self {
        Self {
            ty: StackValueType::Conflict,
            integer_value: 0,
            handle_value: Handle::new(Oop::Null),
        }
    }

    /// Creates an integer `StackValue` (`StackValue(intptr_t value)`).
    #[inline]
    pub fn from_intptr(value: isize) -> Self {
        Self {
            ty: StackValueType::Int,
            integer_value: value,
            handle_value: Handle::new(Oop::Null),
        }
    }

    /// Creates a `jint` `StackValue`.
    #[inline]
    pub fn from_jint(value: i32) -> Self {
        Self::from_intptr(value as isize)
    }

    /// Creates an object `StackValue` (`StackValue(Handle value, intptr_t scalar_replaced)`).
    #[inline]
    pub fn from_handle(value: Handle, scalar_replaced: bool) -> Self {
        debug_assert!(
            !scalar_replaced || value.is_null(),
            "non-null object should not be marked as scalar replaced"
        );
        Self {
            ty: StackValueType::Object,
            integer_value: if scalar_replaced { 1 } else { 0 },
            handle_value: value,
        }
    }

    /// Creates an object `StackValue` from an `Oop`.
    #[inline]
    pub fn from_oop(oop: Oop) -> Self {
        Self::from_handle(Handle::new(oop), false)
    }

    /// Creates a raw object-typed `StackValue` used during deoptimization.
    #[inline]
    pub fn from_raw_object(raw: isize) -> Self {
        Self {
            ty: StackValueType::Object,
            integer_value: raw,
            handle_value: Handle::new(Oop::Null),
        }
    }

    #[inline]
    pub fn value_type(&self) -> StackValueType {
        self.ty
    }

    #[inline]
    pub fn is_object(&self) -> bool {
        self.ty == StackValueType::Object
    }

    #[inline]
    pub fn is_int(&self) -> bool {
        self.ty == StackValueType::Int
    }

    #[inline]
    pub fn is_conflict(&self) -> bool {
        self.ty == StackValueType::Conflict
    }

    #[inline]
    pub fn get_obj(&self) -> Handle {
        assert_eq!(self.ty, StackValueType::Object, "StackValue type check: expected Object");
        self.handle_value
    }

    #[inline]
    pub fn set_obj(&mut self, value: Handle) {
        assert_eq!(self.ty, StackValueType::Object, "StackValue type check: expected Object");
        self.handle_value = value;
    }

    #[inline]
    pub fn obj_is_scalar_replaced(&self) -> bool {
        assert_eq!(self.ty, StackValueType::Object, "StackValue type check: expected Object");
        self.integer_value != 0
    }

    #[inline]
    pub fn get_intptr(&self) -> isize {
        assert_eq!(self.ty, StackValueType::Int, "StackValue type check: expected Int");
        self.integer_value
    }

    #[inline]
    pub fn set_intptr(&mut self, value: isize) {
        assert_eq!(self.ty, StackValueType::Int, "StackValue type check: expected Int");
        self.integer_value = value;
    }

    #[inline]
    pub fn get_jint(&self) -> i32 {
        assert_eq!(self.ty, StackValueType::Int, "StackValue type check: expected Int");
        self.integer_value as i32
    }

    #[inline]
    pub fn set_jint(&mut self, value: i32) {
        assert_eq!(self.ty, StackValueType::Int, "StackValue type check: expected Int");
        self.integer_value = value as isize;
    }

    /// HotSpot `StackValue::equal`: compares two stack values according to type.
    pub fn equal(&self, other: &StackValue) -> bool {
        if self.ty != other.ty {
            return false;
        }
        match self.ty {
            StackValueType::Object => self.handle_value == other.handle_value,
            StackValueType::Int => self.get_jint() == other.get_jint(),
            StackValueType::Conflict => true,
        }
    }
}

impl Default for StackValue {
    fn default() -> Self {
        Self::conflict()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stack_value_int_and_object() {
        let mut iv = StackValue::from_jint(42);
        assert!(iv.is_int());
        assert_eq!(iv.get_jint(), 42);
        iv.set_jint(-7);
        assert_eq!(iv.get_jint(), -7);

        let ov = StackValue::from_oop(Oop::Instance(0x2000));
        assert!(ov.is_object());
        assert!(!ov.obj_is_scalar_replaced());
        assert_eq!(ov.get_obj().resolve(), Oop::Instance(0x2000));

        let sr = StackValue::from_handle(Handle::new(Oop::Null), true);
        assert!(sr.obj_is_scalar_replaced());

        let cv = StackValue::conflict();
        assert!(cv.is_conflict());
        assert!(!iv.equal(&ov));
        assert!(iv.equal(&StackValue::from_jint(-7)));
    }
}
