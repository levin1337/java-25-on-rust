/* Port of OpenJDK 25 HotSpot opto/subtypenode (SubTypeCheckNode) */
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SubTypeCheckNodeInfo {
    pub id: u32,
    pub obj_or_subklass_id: u32,
    pub superklass_id: u32,
}
