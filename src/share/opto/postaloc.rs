/*
 * Port of OpenJDK 25 HotSpot opto/postaloc (Post-Allocation Copy Removal)
 * (share/opto/postaloc.cpp)
 */

/// Post-allocation redundant copy elimination (`PhaseChaitin::post_allocate_copy_removal`).
pub struct PostAllocCopyRemoval;

impl PostAllocCopyRemoval {
    pub fn is_redundant_copy(src_reg: i32, dst_reg: i32) -> bool {
        src_reg >= 0 && src_reg == dst_reg
    }
}
