/*
 * Port of OpenJDK 25 HotSpot MonitorChunk
 * (share/runtime/monitorChunk.hpp / monitorChunk.cpp)
 *
 * Temporary array of `BasicObjectLock` records allocated during deoptimization
 * to hold locks migrated from a compiled frame to interpreted frames.
 */

use super::basicLock::BasicObjectLock;

#[derive(Debug, Clone)]
pub struct MonitorChunk {
    monitors: Vec<BasicObjectLock>,
}

impl MonitorChunk {
    pub fn new(number_on_monitors: usize) -> Self {
        Self {
            monitors: vec![BasicObjectLock::default(); number_on_monitors],
        }
    }

    #[inline]
    pub fn number_on_monitors(&self) -> usize {
        self.monitors.len()
    }

    #[inline]
    pub fn at(&self, index: usize) -> Option<&BasicObjectLock> {
        self.monitors.get(index)
    }

    #[inline]
    pub fn at_mut(&mut self, index: usize) -> Option<&mut BasicObjectLock> {
        self.monitors.get_mut(index)
    }

    #[inline]
    pub fn monitors(&self) -> &[BasicObjectLock] {
        &self.monitors
    }

    #[inline]
    pub fn monitors_mut(&mut self) -> &mut [BasicObjectLock] {
        &mut self.monitors
    }
}
