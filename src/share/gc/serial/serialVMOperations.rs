/* Port of OpenJDK 25 HotSpot gc/serial/serialVMOperations */
pub struct VMGenCollectForAllocation { pub word_size: usize, pub is_tlab: bool }
pub struct VMGenCollectFull { pub gc_cause: u32 }
