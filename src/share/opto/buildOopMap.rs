/*
 * Port of OpenJDK 25 HotSpot opto/buildOopMap
 * (share/opto/buildOopMap.cpp)
 */

use super::optoreg::OptoReg;

/// Exact GC OopMap entry constructed for a C2 safepoint (`BuildOopMap`).
#[derive(Clone, Debug, Default)]
pub struct SafepointOopMap {
    pub pc_offset: usize,
    pub oop_regs: Vec<OptoReg>,
    pub narrow_oop_regs: Vec<OptoReg>,
    pub derived_pairs: Vec<(OptoReg, OptoReg)>,
}

pub struct BuildOopMap;

impl BuildOopMap {
    pub fn build(pc_offset: usize, oop_regs: Vec<OptoReg>) -> SafepointOopMap {
        SafepointOopMap {
            pc_offset,
            oop_regs,
            narrow_oop_regs: Vec::new(),
            derived_pairs: Vec::new(),
        }
    }
}
