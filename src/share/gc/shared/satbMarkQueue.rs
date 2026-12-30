/*
 * Port of OpenJDK 25 HotSpot SATBMarkQueue / SATBMarkQueueSet
 * (share/gc/shared/satbMarkQueue.hpp / satbMarkQueue.cpp)
 */

/// Snapshot-At-The-Beginning pre-write barrier queue (`SATBMarkQueue`).
#[derive(Clone, Debug, Default)]
pub struct SATBMarkQueue {
    pub active: bool,
    pub buffer: Vec<usize>,
}

impl SATBMarkQueue {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_active(&mut self, active: bool) {
        self.active = active;
    }

    pub fn enqueue(&mut self, oop_addr: usize) {
        if self.active && oop_addr != 0 {
            self.buffer.push(oop_addr);
        }
    }

    pub fn drain(&mut self) -> Vec<usize> {
        std::mem::take(&mut self.buffer)
    }
}
