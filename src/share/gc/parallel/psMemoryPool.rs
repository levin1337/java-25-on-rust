/* Port of OpenJDK 25 HotSpot gc/parallel/psMemoryPool */
use crate::share::services::memoryPool::{MemoryPool, PoolType};
pub fn create_ps_old_pool(init: usize, max: usize) -> MemoryPool {
    MemoryPool::new("PS Old Gen", PoolType::Heap, init, max, true, true)
}
