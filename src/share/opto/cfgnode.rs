/* Port of OpenJDK 25 HotSpot opto/cfgnode (share/opto/cfgnode.{hpp,cpp}) */
/// Control-flow Ideal nodes (`RegionNode`, `PhiNode`, `JumpNode`, `CatchNode`, `NeverBranchNode`).
#[derive(Clone, Debug)]
pub struct RegionNode {
    pub id: u32,
    pub control_inputs: Vec<u32>,
}
#[derive(Clone, Debug)]
pub struct PhiNode {
    pub id: u32,
    pub region_id: u32,
    pub inputs: Vec<u32>,
}
