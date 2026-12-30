/* Port of OpenJDK 25 HotSpot opto/loopTransform (share/opto/loopTransform.cpp) */
/// Loop peeling, pre/main/post creation, unrolling, and range-check elimination (`PhaseIdealLoop`).
pub struct LoopTransform;
impl LoopTransform {
    pub fn compute_unroll_factor(body_size: usize, limit: usize) -> usize {
        if body_size == 0 || body_size >= limit { 1 } else { (limit / body_size).min(16).next_power_of_two() / 2 }
    }
}
