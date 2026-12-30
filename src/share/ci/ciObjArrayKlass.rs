/*
 * Port of OpenJDK 25 HotSpot ciObjArrayKlass
 * (share/ci/ciObjArrayKlass.hpp / ciObjArrayKlass.cpp)
 */

use super::ciFlags::CiFlags;
use super::ciKlass::CiKlass;

/// CI wrapper for an object array klass (`ciObjArrayKlass`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CiObjArrayKlass {
    pub klass: CiKlass,
    pub element_klass_name: String,
    pub dimension: u32,
}

impl CiObjArrayKlass {
    pub fn new(ident: u32, ptr: usize, element_klass_name: impl Into<String>, dimension: u32) -> Self {
        let elem = element_klass_name.into();
        let name = format!("{}L{};", "[".repeat(dimension as usize), elem);
        Self {
            klass: CiKlass::new(ident, ptr, name, CiFlags::new(CiFlags::ACC_PUBLIC | CiFlags::ACC_FINAL)),
            element_klass_name: elem,
            dimension,
        }
    }
}
