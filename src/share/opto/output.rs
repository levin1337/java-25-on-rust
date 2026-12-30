/*
 * Port of OpenJDK 25 HotSpot opto/output
 * (share/opto/output.hpp / output.cpp)
 */

use super::c2_CodeStubs::C2CodeStubList;
use super::constantTable::ConstantTable;

/// Final C2 code-emission phase coordinator (`PhaseOutput`).
#[derive(Clone, Debug, Default)]
pub struct PhaseOutput {
    pub constant_table: ConstantTable,
    pub stub_list: C2CodeStubList,
    pub code_size: usize,
    pub frame_slots: usize,
}

impl PhaseOutput {
    pub fn new() -> Self {
        Self::default()
    }
}
