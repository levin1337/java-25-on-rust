/*
 * Port of OpenJDK 25 HotSpot opto/reg_split (Live Range Splitting)
 * (share/opto/reg_split.cpp)
 */

/// Live-range splitting on register pressure spill (`PhaseChaitin::Split`).
pub struct RegSplit;

impl RegSplit {
    pub const MAX_SPLIT_ITERATIONS: usize = 32;
}
