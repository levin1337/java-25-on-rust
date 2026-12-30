/* Port of OpenJDK 25 HotSpot opto/multnode (MultiNode/ProjNode) */
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProjNodeInfo {
    pub id: u32,
    pub multi_node_id: u32,
    pub con: u32,
}
