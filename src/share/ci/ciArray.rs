/*
 * Port of OpenJDK 25 HotSpot ciArray
 * (share/ci/ciArray.hpp / ciArray.cpp)
 */

use super::ciBaseObject::CiBaseObject;

/// CI representation of a Java array object (`ciArray`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CiArray {
    pub base: CiBaseObject,
    pub length: i32,
    pub element_type_char: char,
}

impl CiArray {
    pub fn new(ident: u32, length: i32, element_type_char: char) -> Self {
        Self {
            base: CiBaseObject::new(ident),
            length,
            element_type_char,
        }
    }

    #[inline]
    pub fn length(&self) -> i32 {
        self.length
    }
}
