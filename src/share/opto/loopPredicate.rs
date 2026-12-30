/* Port of OpenJDK 25 HotSpot opto/loopPredicate (share/opto/loopPredicate.cpp) */
pub struct LoopPredicate;
impl LoopPredicate {
    pub fn can_hoist_range_check(is_loop_invariant_array: bool, is_linear_iv: bool) -> bool {
        is_loop_invariant_array && is_linear_iv
    }
}
