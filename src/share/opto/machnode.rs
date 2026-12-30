/* Port of OpenJDK 25 HotSpot opto/machnode (share/opto/machnode.{hpp,cpp}) */
use super::regmask::RegMask;
/// Matched machine-level IR node (`MachNode`).
#[derive(Clone, Debug)]
pub struct MachNode {
    pub id: u32,
    pub rule_name: String,
    pub out_regmask: RegMask,
    pub size_bytes: usize,
}
impl MachNode {
    pub fn new(id: u32, rule_name: impl Into<String>, out_regmask: RegMask) -> Self {
        Self {
            id,
            rule_name: rule_name.into(),
            out_regmask,
            size_bytes: 0,
        }
    }
}
