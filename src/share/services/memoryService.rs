/*
 * Port of OpenJDK 25 HotSpot MemoryService
 * (share/services/memoryService.hpp / memoryService.cpp)
 */

use super::memoryManager::MemoryManager;
use super::memoryPool::{MemoryPool, PoolType};
use super::memoryUsage::MemoryUsage;
use std::sync::{Mutex, OnceLock};

struct MemoryServiceState {
    pools: Vec<MemoryPool>,
    managers: Vec<MemoryManager>,
}

static MEMORY_SERVICE: OnceLock<Mutex<MemoryServiceState>> = OnceLock::new();

fn state() -> &'static Mutex<MemoryServiceState> {
    MEMORY_SERVICE.get_or_init(|| {
        Mutex::new(MemoryServiceState {
            pools: Vec::new(),
            managers: Vec::new(),
        })
    })
}

/// Port of HotSpot `MemoryService`.
pub struct MemoryService;

impl MemoryService {
    pub fn add_memory_pool(pool: MemoryPool) -> usize {
        let mut s = state().lock().unwrap();
        let idx = s.pools.len();
        s.pools.push(pool);
        idx
    }

    pub fn add_memory_manager(mgr: MemoryManager) -> usize {
        let mut s = state().lock().unwrap();
        let idx = s.managers.len();
        s.managers.push(mgr);
        idx
    }

    pub fn num_memory_pools() -> usize {
        state().lock().unwrap().pools.len()
    }

    pub fn num_memory_managers() -> usize {
        state().lock().unwrap().managers.len()
    }

    pub fn add_metaspace_memory_pools(initial_size: usize, max_size: usize) {
        let mut mgr = MemoryManager::metaspace_memory_manager();
        let mut meta = MemoryPool::new("Metaspace", PoolType::NonHeap, initial_size, max_size, true, false);
        meta.add_manager(mgr.name());
        mgr.add_pool(meta.name());
        Self::add_memory_pool(meta);
        Self::add_memory_manager(mgr);
    }

    pub fn add_code_heap_memory_pool(name: &str, initial_size: usize, max_size: usize) {
        let mut mgr = MemoryManager::code_cache_memory_manager();
        let mut pool = MemoryPool::new(name, PoolType::NonHeap, initial_size, max_size, true, false);
        pool.add_manager(mgr.name());
        mgr.add_pool(pool.name());
        Self::add_memory_pool(pool);
        Self::add_memory_manager(mgr);
    }

    pub fn track_memory_usage() {
        let mut s = state().lock().unwrap();
        for pool in &mut s.pools {
            pool.record_peak_memory_usage();
        }
    }

    pub fn snapshot_pool_usages() -> Vec<(String, MemoryUsage)> {
        let s = state().lock().unwrap();
        s.pools
            .iter()
            .map(|p| (p.name().to_string(), p.get_memory_usage()))
            .collect()
    }
}

/// RAII tracker mirroring HotSpot `TraceMemoryManagerStats`.
pub struct TraceMemoryManagerStats {
    gc_manager_name: String,
    start_ms: i64,
    record_gc_begin_time: bool,
    record_gc_end_time: bool,
}

impl TraceMemoryManagerStats {
    pub fn new(gc_manager_name: impl Into<String>, start_ms: i64) -> Self {
        Self {
            gc_manager_name: gc_manager_name.into(),
            start_ms,
            record_gc_begin_time: true,
            record_gc_end_time: true,
        }
    }

    pub fn gc_manager_name(&self) -> &str {
        &self.gc_manager_name
    }

    pub fn start_ms(&self) -> i64 {
        self.start_ms
    }

    pub fn record_gc_begin_time(&self) -> bool {
        self.record_gc_begin_time
    }

    pub fn record_gc_end_time(&self) -> bool {
        self.record_gc_end_time
    }
}
