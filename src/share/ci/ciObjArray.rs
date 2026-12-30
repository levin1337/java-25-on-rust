/*
 * Port of OpenJDK 25 HotSpot ciObjArray
 * (share/ci/ciObjArray.hpp / ciObjArray.cpp)
 */

use super::ciArray::CiArray;

/// CI wrapper for an object array instance (`ciObjArray`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CiObjArray {
    pub array: CiArray,
    pub elements: Vec<usize>,
}

impl CiObjArray {
    pub fn new(ident: u32, elements: Vec<usize>) -> Self {
        let len = elements.len() as i32;
        Self {
            array: CiArray::new(ident, len, 'L'),
            elements,
        }
    }

    pub fn obj_at(&self, index: usize) -> Option<usize> {
        self.elements.get(index).copied()
    }
}
