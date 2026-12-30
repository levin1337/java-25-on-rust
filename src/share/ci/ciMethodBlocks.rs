/*
 * Port of OpenJDK 25 HotSpot ciMethodBlocks
 * (share/ci/ciMethodBlocks.hpp / ciMethodBlocks.cpp)
 *
 * Bytecode basic-block discovery and BCI-to-block lookup for C1/C2.
 */

/// Basic block descriptor (`ciBlock`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CiBlock {
    pub index: usize,
    pub start_bci: usize,
    pub limit_bci: usize,
    pub control_bci: usize,
    pub is_handler: bool,
    pub has_handler: bool,
    pub is_loop_head: bool,
    pub is_ret_target: bool,
}

impl CiBlock {
    pub fn new(index: usize, start_bci: usize) -> Self {
        Self {
            index,
            start_bci,
            limit_bci: start_bci,
            control_bci: start_bci,
            is_handler: false,
            has_handler: false,
            is_loop_head: false,
            is_ret_target: false,
        }
    }

    pub fn contains_bci(&self, bci: usize) -> bool {
        bci >= self.start_bci && bci < self.limit_bci
    }
}

/// Port of HotSpot `ciMethodBlocks`.
#[derive(Clone, Debug)]
pub struct CiMethodBlocks {
    blocks: Vec<CiBlock>,
    bci_to_block: Vec<Option<usize>>,
}

impl CiMethodBlocks {
    /// Discover basic block boundaries from `code_len`, branch target BCIs, and exception handler BCIs.
    pub fn build(code_len: usize, branch_targets: &[usize], handler_bcis: &[usize]) -> Self {
        let mut leaders = vec![false; code_len];
        if code_len > 0 {
            leaders[0] = true;
        }
        for &t in branch_targets {
            if t < code_len {
                leaders[t] = true;
            }
        }
        for &h in handler_bcis {
            if h < code_len {
                leaders[h] = true;
            }
        }

        let mut blocks = Vec::new();
        let mut bci_to_block = vec![None; code_len];
        for bci in 0..code_len {
            if leaders[bci] {
                if let Some(prev) = blocks.last_mut() {
                    let prev: &mut CiBlock = prev;
                    prev.limit_bci = bci;
                    prev.control_bci = bci.saturating_sub(1);
                }
                let idx = blocks.len();
                let mut blk = CiBlock::new(idx, bci);
                blk.is_handler = handler_bcis.contains(&bci);
                blocks.push(blk);
            }
            if let Some(cur) = blocks.last() {
                bci_to_block[bci] = Some(cur.index);
            }
        }
        if let Some(last) = blocks.last_mut() {
            last.limit_bci = code_len;
            last.control_bci = code_len.saturating_sub(1);
        }

        Self {
            blocks,
            bci_to_block,
        }
    }

    pub fn num_blocks(&self) -> usize {
        self.blocks.len()
    }

    pub fn block(&self, idx: usize) -> Option<&CiBlock> {
        self.blocks.get(idx)
    }

    pub fn block_containing(&self, bci: usize) -> Option<&CiBlock> {
        let idx = (*self.bci_to_block.get(bci)?)?;
        self.blocks.get(idx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ci_method_blocks_splits_on_targets_and_handlers() {
        let mb = CiMethodBlocks::build(20, &[6, 12], &[16]);
        assert_eq!(mb.num_blocks(), 4);
        assert_eq!(mb.block_containing(0).unwrap().limit_bci, 6);
        assert_eq!(mb.block_containing(10).unwrap().start_bci, 6);
        assert!(mb.block_containing(16).unwrap().is_handler);
    }
}
