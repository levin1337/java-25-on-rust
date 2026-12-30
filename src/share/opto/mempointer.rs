/* Port of OpenJDK 25 HotSpot opto/mempointer (share/opto/mempointer.{hpp,cpp}) */
use super::noOverflowInt::NoOverflowInt;
/// Linear memory pointer representation `base + sum(scale_i * var_i) + con` (`MemPointer`).
#[derive(Clone, Debug)]
pub struct MemPointer {
    pub base_node_id: u32,
    pub summands: Vec<(u32, NoOverflowInt)>,
    pub con: NoOverflowInt,
    pub size_bytes: usize,
}
impl MemPointer {
    pub fn new(base_node_id: u32, con: i32, size_bytes: usize) -> Self {
        Self {
            base_node_id,
            summands: Vec::new(),
            con: NoOverflowInt::new(con),
            size_bytes,
        }
    }
}
