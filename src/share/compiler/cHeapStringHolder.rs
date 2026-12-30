/*
 * Port of OpenJDK 25 HotSpot CHeapStringHolder
 * (share/compiler/cHeapStringHolder.hpp)
 */

/// Owned C-heap string wrapper (`CHeapStringHolder`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CHeapStringHolder {
    value: Option<String>,
}

impl CHeapStringHolder {
    pub fn new() -> Self {
        Self { value: None }
    }

    pub fn set_string(&mut self, s: impl Into<String>) {
        self.value = Some(s.into());
    }

    pub fn get_string(&self) -> Option<&str> {
        self.value.as_deref()
    }

    pub fn clear(&mut self) {
        self.value = None;
    }
}
