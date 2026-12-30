/*
 * Port of OpenJDK 25 HotSpot ciNullObject
 * (share/ci/ciNullObject.hpp / ciNullObject.cpp)
 */

/// Singleton CI handle representing the Java `null` reference (`ciNullObject`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CiNullObject;

impl CiNullObject {
    pub const fn make() -> Self {
        Self
    }

    pub const fn is_null_object(&self) -> bool {
        true
    }
}
