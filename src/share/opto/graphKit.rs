/* Port of OpenJDK 25 HotSpot opto/graphKit (share/opto/graphKit.{hpp,cpp}) */
/// Sea-of-nodes IR construction helper (`GraphKit`).
#[derive(Clone, Debug, Default)]
pub struct GraphKit {
    pub control_id: u32,
    pub memory_id: u32,
    pub i_o_id: u32,
    pub bci: i32,
}
