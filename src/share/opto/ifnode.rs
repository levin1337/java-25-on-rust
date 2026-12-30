/* Port of OpenJDK 25 HotSpot opto/ifnode (IfNode/IfTrue/IfFalse/RangeCheckNode) */
#[derive(Clone, Debug)]
pub struct IfNodeInfo {
    pub id: u32,
    pub prob: f32,
    pub fcnt: f32,
    pub is_range_check: bool,
}
