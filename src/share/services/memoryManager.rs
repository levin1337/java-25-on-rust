/*
 * Port of OpenJDK 25 HotSpot MemoryManager, GCStatInfo, GCMemoryManager
 * (share/services/memoryManager.hpp / memoryManager.cpp)
 */

use super::memoryUsage::MemoryUsage;

/// Statistics snapshot for a single GC cycle (`GCStatInfo`).
#[derive(Clone, Debug)]
pub struct GCStatInfo {
    index: usize,
    start_time: i64,
    end_time: i64,
    before_gc_usage: Vec<MemoryUsage>,
    after_gc_usage: Vec<MemoryUsage>,
}

impl GCStatInfo {
    pub fn new(num_pools: usize) -> Self {
        Self {
            index: 0,
            start_time: 0,
            end_time: 0,
            before_gc_usage: vec![MemoryUsage::default(); num_pools],
            after_gc_usage: vec![MemoryUsage::default(); num_pools],
        }
    }

    pub fn gc_index(&self) -> usize {
        self.index
    }

    pub fn start_time(&self) -> i64 {
        self.start_time
    }

    pub fn end_time(&self) -> i64 {
        self.end_time
    }

    pub fn duration(&self) -> i64 {
        self.end_time.saturating_sub(self.start_time)
    }

    pub fn usage_array_size(&self) -> usize {
        self.before_gc_usage.len()
    }

    pub fn before_gc_usage_for_pool(&self, pool_index: usize) -> MemoryUsage {
        self.before_gc_usage[pool_index]
    }

    pub fn after_gc_usage_for_pool(&self, pool_index: usize) -> MemoryUsage {
        self.after_gc_usage[pool_index]
    }

    pub fn set_index(&mut self, index: usize) {
        self.index = index;
    }

    pub fn set_start_time(&mut self, time: i64) {
        self.start_time = time;
    }

    pub fn set_end_time(&mut self, time: i64) {
        self.end_time = time;
    }

    pub fn set_before_gc_usage(&mut self, pool_index: usize, usage: MemoryUsage) {
        if pool_index < self.before_gc_usage.len() {
            self.before_gc_usage[pool_index] = usage;
        }
    }

    pub fn set_after_gc_usage(&mut self, pool_index: usize, usage: MemoryUsage) {
        if pool_index < self.after_gc_usage.len() {
            self.after_gc_usage[pool_index] = usage;
        }
    }

    pub fn clear(&mut self) {
        self.index = 0;
        self.start_time = 0;
        self.end_time = 0;
        for u in &mut self.before_gc_usage {
            *u = MemoryUsage::default();
        }
        for u in &mut self.after_gc_usage {
            *u = MemoryUsage::default();
        }
    }
}

/// Port of HotSpot `MemoryManager`.
#[derive(Clone, Debug)]
pub struct MemoryManager {
    name: String,
    pool_names: Vec<String>,
    is_gc: bool,
    gc_end_message: String,
    num_collections: usize,
    accumulated_gc_ms: u64,
    last_gc_stat: Option<GCStatInfo>,
    notification_enabled: bool,
}

impl MemoryManager {
    pub const MAX_NUM_POOLS: usize = 10;

    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            pool_names: Vec::new(),
            is_gc: false,
            gc_end_message: String::new(),
            num_collections: 0,
            accumulated_gc_ms: 0,
            last_gc_stat: None,
            notification_enabled: false,
        }
    }

    pub fn new_gc(name: impl Into<String>, gc_end_message: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            pool_names: Vec::new(),
            is_gc: true,
            gc_end_message: gc_end_message.into(),
            num_collections: 0,
            accumulated_gc_ms: 0,
            last_gc_stat: None,
            notification_enabled: false,
        }
    }

    pub fn code_cache_memory_manager() -> Self {
        Self::new("CodeCacheManager")
    }

    pub fn metaspace_memory_manager() -> Self {
        Self::new("Metaspace Manager")
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn is_gc_memory_manager(&self) -> bool {
        self.is_gc
    }

    pub fn gc_end_message(&self) -> &str {
        &self.gc_end_message
    }

    pub fn num_memory_pools(&self) -> usize {
        self.pool_names.len()
    }

    pub fn pool_names(&self) -> &[String] {
        &self.pool_names
    }

    pub fn add_pool(&mut self, pool_name: impl Into<String>) -> usize {
        let idx = self.pool_names.len();
        if idx < Self::MAX_NUM_POOLS {
            self.pool_names.push(pool_name.into());
        }
        idx
    }

    pub fn num_collections(&self) -> usize {
        self.num_collections
    }

    pub fn accumulated_gc_ms(&self) -> u64 {
        self.accumulated_gc_ms
    }

    pub fn set_notification_enabled(&mut self, enabled: bool) {
        self.notification_enabled = enabled;
    }

    pub fn is_notification_enabled(&self) -> bool {
        self.notification_enabled
    }

    pub fn record_gc_cycle(&mut self, start_ms: i64, end_ms: i64, before: Vec<MemoryUsage>, after: Vec<MemoryUsage>) {
        self.num_collections += 1;
        let dur = end_ms.saturating_sub(start_ms).max(0) as u64;
        self.accumulated_gc_ms += dur;
        let mut stat = GCStatInfo::new(before.len().max(after.len()));
        stat.set_index(self.num_collections);
        stat.set_start_time(start_ms);
        stat.set_end_time(end_ms);
        for (i, u) in before.into_iter().enumerate() {
            stat.set_before_gc_usage(i, u);
        }
        for (i, u) in after.into_iter().enumerate() {
            stat.set_after_gc_usage(i, u);
        }
        self.last_gc_stat = Some(stat);
    }

    pub fn last_gc_stat(&self) -> Option<&GCStatInfo> {
        self.last_gc_stat.as_ref()
    }
}
