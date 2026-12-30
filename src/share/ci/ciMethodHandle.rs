/*
 * Port of OpenJDK 25 HotSpot ciMethodHandle
 * (share/ci/ciMethodHandle.hpp / ciMethodHandle.cpp)
 */

/// CI wrapper for `java.lang.invoke.MethodHandle` (`ciMethodHandle`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CiMethodHandle {
    pub ident: u32,
    pub method_type_sig: String,
    pub form_method_name: Option<String>,
}

impl CiMethodHandle {
    pub fn new(ident: u32, method_type_sig: impl Into<String>) -> Self {
        Self {
            ident,
            method_type_sig: method_type_sig.into(),
            form_method_name: None,
        }
    }
}
