/*
 * Port of OpenJDK 25 HotSpot ciMethodType
 * (share/ci/ciMethodType.hpp / ciMethodType.cpp)
 */

/// CI wrapper for `java.lang.invoke.MethodType` (`ciMethodType`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CiMethodType {
    pub ident: u32,
    pub rtype: String,
    pub ptypes: Vec<String>,
}

impl CiMethodType {
    pub fn new(ident: u32, rtype: impl Into<String>, ptypes: Vec<String>) -> Self {
        Self {
            ident,
            rtype: rtype.into(),
            ptypes,
        }
    }

    pub fn ptype_count(&self) -> usize {
        self.ptypes.len()
    }
}
