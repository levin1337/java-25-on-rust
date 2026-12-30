/*
 * Port of OpenJDK 25 HotSpot opto/vectorization (VLoop / VLoopAnalyzer)
 * (share/opto/vectorization.hpp / vectorization.cpp)
 */

/// Analyzed vectorizable loop descriptor (`VLoop`).
#[derive(Clone, Debug, Default)]
pub struct VLoop {
    pub loop_node_id: u32,
    pub iv_stride: i32,
    pub is_valid: bool,
}
