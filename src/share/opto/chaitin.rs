/*
 * Port of OpenJDK 25 HotSpot opto/chaitin (Chaitin-Briggs Graph-Coloring Register Allocator)
 * (share/opto/chaitin.hpp / chaitin.cpp)
 */

use super::ifg::PhaseIFG;
use super::optoreg::OptoReg;
use super::regmask::RegMask;

/// Live Range descriptor (`LRG`).
#[derive(Clone, Debug)]
pub struct LiveRange {
    pub id: u32,
    pub mask: RegMask,
    pub reg: OptoReg,
    pub spill_cost: f32,
}

impl LiveRange {
    pub fn new(id: u32, mask: RegMask) -> Self {
        Self {
            id,
            mask,
            reg: OptoReg::BAD,
            spill_cost: 1.0,
        }
    }
}

/// Port of HotSpot C2 `PhaseChaitin`.
#[derive(Clone, Debug, Default)]
pub struct PhaseChaitin {
    pub lrgs: Vec<LiveRange>,
    pub ifg: PhaseIFG,
}

impl PhaseChaitin {
    pub fn new(num_lrg: usize) -> Self {
        Self {
            lrgs: Vec::with_capacity(num_lrg),
            ifg: PhaseIFG::new(num_lrg),
        }
    }
}
