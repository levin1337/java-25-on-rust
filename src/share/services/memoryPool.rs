/*
 * Port of OpenJDK 25 HotSpot MemoryPool
 * (share/services/memoryPool.hpp / memoryPool.cpp)
 */

use super::lowMemoryDetector::{SensorInfo, ThresholdSupport};
use super::memoryUsage::MemoryUsage;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PoolType {
    Heap = 1,
    NonHeap = 2,
}

/// Port of HotSpot `MemoryPool`.
#[derive(Debug)]
pub struct MemoryPool {
    name: String,
    pool_type: PoolType,
    initial_size: usize,
    max_size: usize,
    available_for_allocation: bool,
    manager_names: Vec<String>,
    current_usage: MemoryUsage,
    peak_usage: MemoryUsage,
    after_gc_usage: MemoryUsage,
    usage_threshold: ThresholdSupport,
    gc_usage_threshold: ThresholdSupport,
    usage_sensor: SensorInfo,
    gc_usage_sensor: SensorInfo,
}

impl MemoryPool {
    pub const MAX_NUM_MANAGERS: usize = 5;

    pub fn new(
        name: impl Into<String>,
        pool_type: PoolType,
        init_size: usize,
        max_size: usize,
        support_usage_threshold: bool,
        support_gc_threshold: bool,
    ) -> Self {
        let initial = MemoryUsage::new(init_size, 0, init_size, max_size);
        Self {
            name: name.into(),
            pool_type,
            initial_size: init_size,
            max_size,
            available_for_allocation: true,
            manager_names: Vec::new(),
            current_usage: initial,
            peak_usage: initial,
            after_gc_usage: MemoryUsage::default(),
            usage_threshold: ThresholdSupport::new(support_usage_threshold, false),
            gc_usage_threshold: ThresholdSupport::new(support_gc_threshold, false),
            usage_sensor: SensorInfo::new(),
            gc_usage_sensor: SensorInfo::new(),
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn is_heap(&self) -> bool {
        self.pool_type == PoolType::Heap
    }

    pub fn is_non_heap(&self) -> bool {
        self.pool_type == PoolType::NonHeap
    }

    pub fn initial_size(&self) -> usize {
        self.initial_size
    }

    pub fn max_size(&self) -> usize {
        self.max_size
    }

    pub fn num_memory_managers(&self) -> usize {
        self.manager_names.len()
    }

    pub fn memory_manager_names(&self) -> &[String] {
        &self.manager_names
    }

    pub fn add_manager(&mut self, mgr_name: impl Into<String>) {
        if self.manager_names.len() < Self::MAX_NUM_MANAGERS {
            self.manager_names.push(mgr_name.into());
        }
    }

    pub fn available_for_allocation(&self) -> bool {
        self.available_for_allocation
    }

    pub fn set_available_for_allocation(&mut self, value: bool) -> bool {
        let prev = self.available_for_allocation;
        self.available_for_allocation = value;
        prev
    }

    pub fn get_memory_usage(&self) -> MemoryUsage {
        self.current_usage
    }

    pub fn update_memory_usage(&mut self, usage: MemoryUsage) {
        self.current_usage = usage;
        self.record_peak_memory_usage();
    }

    pub fn record_peak_memory_usage(&mut self) {
        let cur = self.current_usage;
        let peak_used = cur.used().max(self.peak_usage.used());
        let peak_committed = cur.committed().max(self.peak_usage.committed());
        let peak_max = if cur.max_size() == MemoryUsage::undefined_size()
            || self.peak_usage.max_size() == MemoryUsage::undefined_size()
        {
            MemoryUsage::undefined_size()
        } else {
            cur.max_size().max(self.peak_usage.max_size())
        };
        self.peak_usage = MemoryUsage::new(cur.init_size(), peak_used, peak_committed, peak_max);
    }

    pub fn get_peak_memory_usage(&mut self) -> MemoryUsage {
        self.record_peak_memory_usage();
        self.peak_usage
    }

    pub fn reset_peak_memory_usage(&mut self) {
        self.peak_usage = self.current_usage;
    }

    pub fn get_last_collection_usage(&self) -> MemoryUsage {
        self.after_gc_usage
    }

    pub fn set_last_collection_usage(&mut self, usage: MemoryUsage) {
        self.after_gc_usage = usage;
    }

    pub fn usage_threshold(&self) -> &ThresholdSupport {
        &self.usage_threshold
    }

    pub fn usage_threshold_mut(&mut self) -> &mut ThresholdSupport {
        &mut self.usage_threshold
    }

    pub fn gc_usage_threshold(&self) -> &ThresholdSupport {
        &self.gc_usage_threshold
    }

    pub fn gc_usage_threshold_mut(&mut self) -> &mut ThresholdSupport {
        &mut self.gc_usage_threshold
    }

    pub fn usage_sensor(&self) -> &SensorInfo {
        &self.usage_sensor
    }

    pub fn gc_usage_sensor(&self) -> &SensorInfo {
        &self.gc_usage_sensor
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_pool_tracks_peak_and_reset() {
        let mut pool = MemoryPool::new("Tenured Gen", PoolType::Heap, 1024, 8192, true, true);
        pool.update_memory_usage(MemoryUsage::new(1024, 4096, 4096, 8192));
        pool.update_memory_usage(MemoryUsage::new(1024, 2048, 4096, 8192));
        assert_eq!(pool.get_peak_memory_usage().used(), 4096);
        pool.reset_peak_memory_usage();
        assert_eq!(pool.get_peak_memory_usage().used(), 2048);
    }
}
