/*
 * Port of OpenJDK 25 HotSpot PreservedMarks
 * (share/gc/shared/preservedMarks.hpp / preservedMarks.cpp)
 */

/// Saves and restores displaced `markWord`s during forwarding-pointer GC compaction (`PreservedMarks`).
#[derive(Clone, Debug, Default)]
pub struct PreservedMarks {
    stack: Vec<(usize, u64)>,
}

impl PreservedMarks {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, oop_addr: usize, mark_word: u64) {
        self.stack.push((oop_addr, mark_word));
    }

    pub fn restore_all<F: FnMut(usize, u64)>(&mut self, mut apply: F) {
        while let Some((oop, mark)) = self.stack.pop() {
            apply(oop, mark);
        }
    }

    pub fn size(&self) -> usize {
        self.stack.len()
    }
}
