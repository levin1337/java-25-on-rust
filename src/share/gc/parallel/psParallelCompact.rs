/* Port of OpenJDK 25 HotSpot gc/parallel/psParallelCompact */
pub struct PSParallelCompact;
impl PSParallelCompact {
    pub const REGION_SIZE_BYTES: usize = 512 * 1024;
    pub fn invoke(_maximum_heap_compaction: bool) {}
}
