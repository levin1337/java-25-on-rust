/*
 * Port of OpenJDK 25 HotSpot ciTypeArray
 * (share/ci/ciTypeArray.hpp / ciTypeArray.cpp)
 */

use super::ciArray::CiArray;

/// CI wrapper for a primitive array instance (`ciTypeArray`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CiTypeArray {
    pub array: CiArray,
    pub raw_bytes: Vec<u8>,
}

impl CiTypeArray {
    pub fn new(ident: u32, length: i32, elem_char: char, raw_bytes: Vec<u8>) -> Self {
        Self {
            array: CiArray::new(ident, length, elem_char),
            raw_bytes,
        }
    }

    pub fn byte_at(&self, index: usize) -> Option<i8> {
        self.raw_bytes.get(index).map(|&b| b as i8)
    }
}
