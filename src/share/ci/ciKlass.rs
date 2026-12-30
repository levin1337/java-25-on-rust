/*
 * Port of OpenJDK 25 HotSpot ciKlass
 * (share/ci/ciKlass.hpp / ciKlass.cpp)
 */

use super::ciFlags::CiFlags;
use super::ciMetadata::CiMetadata;

/// Compiler Interface representation of a VM `Klass` (`ciKlass`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CiKlass {
    pub meta: CiMetadata,
    pub name: String,
    pub flags: CiFlags,
    pub super_depth: u32,
    pub layout_helper: i32,
}

impl CiKlass {
    pub fn new(ident: u32, ptr: usize, name: impl Into<String>, flags: CiFlags) -> Self {
        Self {
            meta: CiMetadata::new(ident, ptr),
            name: name.into(),
            flags,
            super_depth: 0,
            layout_helper: 0,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn is_loaded(&self) -> bool {
        self.meta.is_loaded()
    }

    pub fn is_interface(&self) -> bool {
        self.flags.is_interface()
    }

    pub fn is_abstract(&self) -> bool {
        self.flags.is_abstract()
    }
}
