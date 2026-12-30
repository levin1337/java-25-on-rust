/*
 * Port of OpenJDK 25 HotSpot oopCast (share/oops/oopCast.inline.hpp)
 *
 * Checked downcasting of generic `Oop` values to specialized oop handle types
 * (`InstanceOopHandle`, `ArrayOopHandle`, `ObjArrayOopHandle`, `TypeArrayOopHandle`).
 */

use super::oop::Oop;
use super::oopsHierarchy::{
    ArrayOopHandle, InstanceOopHandle, ObjArrayOopHandle, TypeArrayOopHandle,
};

/// Trait implemented by concrete oop subtypes that can be checked and cast from `Oop`.
pub trait OopCastTarget: Sized {
    fn is_oop_type(the_oop: Oop) -> bool;
    fn from_oop_unchecked(the_oop: Oop) -> Self;
}

impl OopCastTarget for InstanceOopHandle {
    #[inline]
    fn is_oop_type(the_oop: Oop) -> bool {
        the_oop.is_instance()
    }

    #[inline]
    fn from_oop_unchecked(the_oop: Oop) -> Self {
        Self(the_oop)
    }
}

impl OopCastTarget for ArrayOopHandle {
    #[inline]
    fn is_oop_type(the_oop: Oop) -> bool {
        the_oop.is_array()
    }

    #[inline]
    fn from_oop_unchecked(the_oop: Oop) -> Self {
        Self(the_oop)
    }
}

impl OopCastTarget for ObjArrayOopHandle {
    #[inline]
    fn is_oop_type(the_oop: Oop) -> bool {
        matches!(the_oop, Oop::ObjArray(_))
    }

    #[inline]
    fn from_oop_unchecked(the_oop: Oop) -> Self {
        Self(the_oop)
    }
}

impl OopCastTarget for TypeArrayOopHandle {
    #[inline]
    fn is_oop_type(the_oop: Oop) -> bool {
        matches!(the_oop, Oop::TypeArray(_))
    }

    #[inline]
    fn from_oop_unchecked(the_oop: Oop) -> Self {
        Self(the_oop)
    }
}

/// Checks whether `the_oop` is of target type `T` (`is_oop_type<T>`).
#[inline]
pub fn is_oop_type<T: OopCastTarget>(the_oop: Oop) -> bool {
    T::is_oop_type(the_oop)
}

/// Checked downcast mirroring HotSpot's `oop_cast<R>(oop)`.
/// Panics in debug builds (and asserts) on invalid cast.
#[inline]
pub fn oop_cast<R: OopCastTarget>(the_oop: Oop) -> R {
    debug_assert!(is_oop_type::<R>(the_oop), "Invalid oop_cast");
    R::from_oop_unchecked(the_oop)
}

/// Fallible downcast returning `None` if `the_oop` does not match `R`.
#[inline]
pub fn try_oop_cast<R: OopCastTarget>(the_oop: Oop) -> Option<R> {
    if is_oop_type::<R>(the_oop) {
        Some(R::from_oop_unchecked(the_oop))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checked_casts() {
        let inst = Oop::Instance(1);
        let obj_arr = Oop::ObjArray(2);
        let type_arr = Oop::TypeArray(3);

        assert!(is_oop_type::<InstanceOopHandle>(inst));
        assert!(!is_oop_type::<ArrayOopHandle>(inst));
        assert_eq!(oop_cast::<InstanceOopHandle>(inst).as_oop(), inst);

        assert!(is_oop_type::<ArrayOopHandle>(obj_arr));
        assert!(is_oop_type::<ObjArrayOopHandle>(obj_arr));
        assert!(try_oop_cast::<TypeArrayOopHandle>(obj_arr).is_none());

        assert!(is_oop_type::<ArrayOopHandle>(type_arr));
        assert!(is_oop_type::<TypeArrayOopHandle>(type_arr));
        assert_eq!(oop_cast::<TypeArrayOopHandle>(type_arr).as_oop(), type_arr);
    }
}
