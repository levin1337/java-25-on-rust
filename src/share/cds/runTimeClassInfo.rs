/*
 * Port of OpenJDK 25 HotSpot RunTimeClassInfo
 * (share/cds/runTimeClassInfo.hpp / runTimeClassInfo.cpp)
 */

/// Runtime shared class entry stored in CDS archive (`RunTimeClassInfo`).
#[derive(Clone, Debug)]
pub struct RunTimeClassInfo {
    pub klass_name: String,
    pub klass_offset: usize,
    pub num_verifier_constraints: u32,
    pub num_loader_constraints: u32,
}

impl RunTimeClassInfo {
    pub fn new(klass_name: impl Into<String>, klass_offset: usize) -> Self {
        Self {
            klass_name: klass_name.into(),
            klass_offset,
            num_verifier_constraints: 0,
            num_loader_constraints: 0,
        }
    }
}
