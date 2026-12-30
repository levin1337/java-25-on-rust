/*
 * Port of OpenJDK 25 HotSpot LowMemoryDetector, ThresholdSupport, SensorInfo
 * (share/services/lowMemoryDetector.hpp / lowMemoryDetector.cpp)
 */

use super::memoryUsage::MemoryUsage;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicUsize, Ordering};

/// High/low threshold configuration for a `MemoryPool`.
#[derive(Clone, Debug)]
pub struct ThresholdSupport {
    support_high_threshold: bool,
    support_low_threshold: bool,
    high_threshold: usize,
    low_threshold: usize,
}

impl ThresholdSupport {
    pub fn new(support_high: bool, support_low: bool) -> Self {
        Self {
            support_high_threshold: support_high,
            support_low_threshold: support_low,
            high_threshold: 0,
            low_threshold: 0,
        }
    }

    #[inline]
    pub fn high_threshold(&self) -> usize {
        self.high_threshold
    }

    #[inline]
    pub fn low_threshold(&self) -> usize {
        self.low_threshold
    }

    #[inline]
    pub fn is_high_threshold_supported(&self) -> bool {
        self.support_high_threshold
    }

    #[inline]
    pub fn is_low_threshold_supported(&self) -> bool {
        self.support_low_threshold
    }

    #[inline]
    pub fn is_high_threshold_crossed(&self, usage: MemoryUsage) -> bool {
        self.support_high_threshold && self.high_threshold > 0 && usage.used() >= self.high_threshold
    }

    #[inline]
    pub fn is_low_threshold_crossed(&self, usage: MemoryUsage) -> bool {
        self.support_low_threshold && self.low_threshold > 0 && usage.used() < self.low_threshold
    }

    pub fn set_high_threshold(&mut self, new_threshold: usize) -> usize {
        debug_assert!(self.support_high_threshold);
        debug_assert!(new_threshold >= self.low_threshold);
        let prev = self.high_threshold;
        self.high_threshold = new_threshold;
        prev
    }

    pub fn set_low_threshold(&mut self, new_threshold: usize) -> usize {
        debug_assert!(self.support_low_threshold);
        debug_assert!(new_threshold <= self.high_threshold);
        let prev = self.low_threshold;
        self.low_threshold = new_threshold;
        prev
    }
}

/// Low-memory alarm sensor state mirrored to `sun.management.Sensor`.
#[derive(Debug)]
pub struct SensorInfo {
    sensor_on: AtomicBool,
    sensor_count: AtomicUsize,
    pending_trigger_count: AtomicI64,
    pending_clear_count: AtomicI64,
}

impl Default for SensorInfo {
    fn default() -> Self {
        Self::new()
    }
}

impl SensorInfo {
    pub fn new() -> Self {
        Self {
            sensor_on: AtomicBool::new(false),
            sensor_count: AtomicUsize::new(0),
            pending_trigger_count: AtomicI64::new(0),
            pending_clear_count: AtomicI64::new(0),
        }
    }

    #[inline]
    pub fn is_on(&self) -> bool {
        self.sensor_on.load(Ordering::Acquire)
    }

    #[inline]
    pub fn count(&self) -> usize {
        self.sensor_count.load(Ordering::Acquire)
    }

    #[inline]
    pub fn has_pending_requests(&self) -> bool {
        self.pending_trigger_count.load(Ordering::Acquire) > 0
            || self.pending_clear_count.load(Ordering::Acquire) > 0
    }

    pub fn set_gauge_sensor_level(&self, usage: MemoryUsage, high_thr: &ThresholdSupport) {
        let is_over_high = high_thr.is_high_threshold_crossed(usage);
        let is_below_low = high_thr.is_low_threshold_crossed(usage);
        if is_over_high && !self.is_on() {
            self.sensor_on.store(true, Ordering::Release);
            self.sensor_count.fetch_add(1, Ordering::AcqRel);
            self.pending_trigger_count.fetch_add(1, Ordering::AcqRel);
        } else if !is_over_high && (is_below_low || !high_thr.is_low_threshold_supported()) && self.is_on() {
            self.sensor_on.store(false, Ordering::Release);
            self.pending_clear_count.fetch_add(1, Ordering::AcqRel);
        }
    }

    pub fn set_counter_sensor_level(&self, usage: MemoryUsage, high_thr: &ThresholdSupport) {
        let is_over_high = high_thr.is_high_threshold_crossed(usage);
        if is_over_high {
            self.sensor_on.store(true, Ordering::Release);
            self.sensor_count.fetch_add(1, Ordering::AcqRel);
            self.pending_trigger_count.fetch_add(1, Ordering::AcqRel);
        } else if self.is_on() {
            self.sensor_on.store(false, Ordering::Release);
            self.pending_clear_count.fetch_add(1, Ordering::AcqRel);
        }
    }

    pub fn process_pending_requests(&self) -> (i64, i64) {
        let triggers = self.pending_trigger_count.swap(0, Ordering::AcqRel);
        let clears = self.pending_clear_count.swap(0, Ordering::AcqRel);
        (triggers, clears)
    }
}

static ENABLED_FOR_COLLECTED_POOLS: AtomicBool = AtomicBool::new(false);

/// Coordinator for low-memory detection across pools (`LowMemoryDetector`).
pub struct LowMemoryDetector;

impl LowMemoryDetector {
    #[inline]
    pub fn is_enabled_for_collected_pools() -> bool {
        ENABLED_FOR_COLLECTED_POOLS.load(Ordering::Acquire)
    }

    #[inline]
    pub fn set_enabled_for_collected_pools(enabled: bool) {
        ENABLED_FOR_COLLECTED_POOLS.store(enabled, Ordering::Release);
    }

    pub fn detect_low_memory(usage: MemoryUsage, threshold: &ThresholdSupport, sensor: &SensorInfo) {
        sensor.set_gauge_sensor_level(usage, threshold);
    }

    pub fn detect_after_gc_memory(usage: MemoryUsage, threshold: &ThresholdSupport, sensor: &SensorInfo) {
        sensor.set_counter_sensor_level(usage, threshold);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sensor_triggers_and_clears_across_threshold() {
        let mut thr = ThresholdSupport::new(true, false);
        thr.set_high_threshold(1000);
        let sensor = SensorInfo::new();

        LowMemoryDetector::detect_low_memory(MemoryUsage::new(0, 500, 2000, 4000), &thr, &sensor);
        assert!(!sensor.is_on());
        assert_eq!(sensor.count(), 0);

        LowMemoryDetector::detect_low_memory(MemoryUsage::new(0, 1200, 2000, 4000), &thr, &sensor);
        assert!(sensor.is_on());
        assert_eq!(sensor.count(), 1);
        assert!(sensor.has_pending_requests());

        LowMemoryDetector::detect_low_memory(MemoryUsage::new(0, 800, 2000, 4000), &thr, &sensor);
        assert!(!sensor.is_on());
        assert_eq!(sensor.process_pending_requests(), (1, 1));
    }
}
