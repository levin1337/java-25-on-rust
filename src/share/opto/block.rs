/*
 * Port of OpenJDK 25 HotSpot opto/block (CFG Basic Block & PhaseCFG)
 * (share/opto/block.hpp / block.cpp)
 */

/// Scheduled C2 basic block (`Block`).
#[derive(Clone, Debug, Default)]
pub struct C2Block {
    pub pre_order: u32,
    pub dom_depth: u32,
    pub idom: Option<u32>,
    pub freq: f32,
    pub preds: Vec<u32>,
    pub succs: Vec<u32>,
    pub nodes: Vec<u32>,
}

/// C2 Control Flow Graph (`PhaseCFG`).
#[derive(Clone, Debug, Default)]
pub struct PhaseCFG {
    pub blocks: Vec<C2Block>,
}

impl PhaseCFG {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_block(&mut self, block: C2Block) -> u32 {
        let id = self.blocks.len() as u32;
        self.blocks.push(block);
        id
    }

    pub fn number_of_blocks(&self) -> usize {
        self.blocks.len()
    }
}
