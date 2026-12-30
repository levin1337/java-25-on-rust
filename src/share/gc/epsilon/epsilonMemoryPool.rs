/* Port of OpenJDK 25 HotSpot gc/epsilon/epsilonMemoryPool */
use crate::share::services::memoryPool::{MemoryPool, PoolType};
pub fn create_epsilon_memory_pool(init: usize, max: usize) -> MemoryPool {
    MemoryPool::new("Epsilon Heap", PoolType::Heap, init, max, true, false)
}
