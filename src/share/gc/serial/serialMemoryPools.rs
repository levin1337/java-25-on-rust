/* Port of OpenJDK 25 HotSpot gc/serial/serialMemoryPools */
use crate::share::services::memoryPool::{MemoryPool, PoolType};
pub fn create_serial_pools(young_max: usize, old_max: usize) -> Vec<MemoryPool> {
    vec![
        MemoryPool::new("Eden Space", PoolType::Heap, young_max / 2, young_max, false, true),
        MemoryPool::new("Survivor Space", PoolType::Heap, young_max / 8, young_max / 4, false, true),
        MemoryPool::new("Tenured Gen", PoolType::Heap, old_max / 2, old_max, true, true),
    ]
}
