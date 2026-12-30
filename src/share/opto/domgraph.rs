/*
 * Port of OpenJDK 25 HotSpot opto/domgraph (Cooper-Harvey-Kennedy Dominators)
 * (share/opto/domgraph.cpp)
 */

/// Immediate dominator tree computation (`PhaseCFG::build_dominator_tree`).
pub struct DomGraph;

impl DomGraph {
    /// Compute immediate dominators for blocks `0..n` given `preds[b]` in RPO order (`0` = entry).
    pub fn compute_idoms(n: usize, preds: &[Vec<usize>]) -> Vec<Option<usize>> {
        let mut idoms: Vec<Option<usize>> = vec![None; n];
        if n == 0 {
            return idoms;
        }
        idoms[0] = Some(0);

        let intersect = |idoms: &[Option<usize>], mut b1: usize, mut b2: usize| -> usize {
            while b1 != b2 {
                while b1 > b2 {
                    b1 = idoms[b1].unwrap_or(0);
                }
                while b2 > b1 {
                    b2 = idoms[b2].unwrap_or(0);
                }
            }
            b1
        };

        let mut changed = true;
        while changed {
            changed = false;
            for b in 1..n {
                let mut new_idom = None;
                for &p in &preds[b] {
                    if idoms[p].is_some() {
                        new_idom = Some(match new_idom {
                            None => p,
                            Some(cur) => intersect(&idoms, p, cur),
                        });
                    }
                }
                if new_idom != idoms[b] {
                    idoms[b] = new_idom;
                    changed = true;
                }
            }
        }
        idoms
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn domgraph_diamond_cfg() {
        // 0 -> 1, 0 -> 2, 1 -> 3, 2 -> 3
        let preds = vec![vec![], vec![0], vec![0], vec![1, 2]];
        let idoms = DomGraph::compute_idoms(4, &preds);
        assert_eq!(idoms, vec![Some(0), Some(0), Some(0), Some(0)]);
    }
}
