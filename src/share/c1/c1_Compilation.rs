/*
 * Port of OpenJDK 25 HotSpot c1_Compilation
 * (share/c1/c1_Compilation.hpp / c1_Compilation.cpp)
 */

/// Top-level C1 compilation session state (`Compilation`).
#[derive(Clone, Debug)]
pub struct C1Compilation {
    pub method_name: String,
    pub osr_bci: i32,
    pub comp_level: i32,
    pub bailout_msg: Option<String>,
    pub has_fpu_code: bool,
    pub has_unsafe_access: bool,
    pub would_profile: bool,
}

impl C1Compilation {
    pub fn new(method_name: impl Into<String>, osr_bci: i32, comp_level: i32) -> Self {
        Self {
            method_name: method_name.into(),
            osr_bci,
            comp_level,
            bailout_msg: None,
            has_fpu_code: false,
            has_unsafe_access: false,
            would_profile: comp_level == 3,
        }
    }

    pub fn is_osr_compile(&self) -> bool {
        self.osr_bci != -1
    }

    pub fn bailout(&mut self, msg: impl Into<String>) {
        if self.bailout_msg.is_none() {
            self.bailout_msg = Some(msg.into());
        }
    }

    pub fn bailed_out(&self) -> bool {
        self.bailout_msg.is_some()
    }
}
