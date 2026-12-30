/* Port of OpenJDK 25 HotSpot opto/loopnode (share/opto/loopnode.{hpp,cpp}) */
pub use super::loop_analysis::*;
/// Loop tree node (`IdealLoopTree`).
#[derive(Clone, Debug, Default)]
pub struct IdealLoopTree {
    pub head_id: u32,
    pub tail_id: u32,
    pub nest_depth: u32,
    pub is_counted: bool,
    pub is_inner: bool,
}
