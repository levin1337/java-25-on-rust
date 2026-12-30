/*
 * Port of OpenJDK 25 HotSpot ciTypeArrayKlass
 * (share/ci/ciTypeArrayKlass.hpp / ciTypeArrayKlass.cpp)
 */

use super::ciFlags::CiFlags;
use super::ciKlass::CiKlass;

/// CI wrapper for a primitive array klass (`ciTypeArrayKlass`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CiTypeArrayKlass {
    pub klass: CiKlass,
    pub element_type_char: char,
    pub log2_element_size: u8,
}

impl CiTypeArrayKlass {
    pub fn new(ident: u32, ptr: usize, element_type_char: char, log2_element_size: u8) -> Self {
        Self {
            klass: CiKlass::new(
                ident,
                ptr,
                format!("[{element_type_char}"),
                CiFlags::new(CiFlags::ACC_PUBLIC | CiFlags::ACC_FINAL),
            ),
            element_type_char,
            log2_element_size,
        }
    }

    pub fn element_size(&self) -> usize {
        1usize << self.log2_element_size
    }
}
