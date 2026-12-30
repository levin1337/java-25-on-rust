/*
 * Port of OpenJDK 25 HotSpot ciCallSite
 * (share/ci/ciCallSite.hpp / ciCallSite.cpp)
 */

/// CI wrapper for `java.lang.invoke.CallSite` (`ciCallSite`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CiCallSite {
    pub ident: u32,
    pub is_constant: bool,
    pub target_handle_id: usize,
    pub context_klass_name: Option<String>,
}

impl CiCallSite {
    pub fn new(ident: u32, is_constant: bool, target_handle_id: usize) -> Self {
        Self {
            ident,
            is_constant,
            target_handle_id,
            context_klass_name: None,
        }
    }

    pub fn is_constant_call_site(&self) -> bool {
        self.is_constant
    }
}
