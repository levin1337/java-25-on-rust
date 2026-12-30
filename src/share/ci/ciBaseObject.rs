/*
 * Port of OpenJDK 25 HotSpot ciBaseObject
 * (share/ci/ciBaseObject.hpp)
 */

/// Root type for all Compiler Interface (CI) handles (`ciBaseObject`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CiBaseObject {
    ident: u32,
}

impl CiBaseObject {
    pub const fn new(ident: u32) -> Self {
        Self { ident }
    }

    #[inline]
    pub const fn ident(&self) -> u32 {
        self.ident
    }

    #[inline]
    pub fn set_ident(&mut self, id: u32) {
        self.ident = id;
    }
}
