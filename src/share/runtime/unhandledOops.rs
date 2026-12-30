/*
 * Port of OpenJDK 25 HotSpot UnhandledOops
 * (share/runtime/unhandledOops.hpp / unhandledOops.cpp)
 *
 * Debug-mode verification infrastructure (`-XX:+CheckUnhandledOops`) that
 * registers naked stack-local `oop*` addresses on each thread and zaps them
 * with `BAD_OOP_ADDR` across potential safepoints unless explicitly whitelisted.
 */

/// Recognizable poison value written into naked oops across safepoints (`BAD_OOP_ADDR`).
#[cfg(target_pointer_width = "64")]
pub const BAD_OOP_ADDR: usize = 0xFFFF_FFFF_FFFF_FFF1;

#[cfg(target_pointer_width = "32")]
pub const BAD_OOP_ADDR: usize = 0xFFFF_FFF1;

/// One registered stack-local oop slot (`UnhandledOopEntry`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnhandledOopEntry {
    oop_ptr: usize,
    ok_for_gc: bool,
}

impl UnhandledOopEntry {
    #[inline]
    pub const fn new(oop_ptr: usize) -> Self {
        Self {
            oop_ptr,
            ok_for_gc: false,
        }
    }

    #[inline]
    pub const fn oop_ptr(&self) -> usize {
        self.oop_ptr
    }

    #[inline]
    pub const fn is_ok_for_gc(&self) -> bool {
        self.ok_for_gc
    }

    #[inline]
    pub const fn matches(&self, op: usize) -> bool {
        self.oop_ptr == op
    }
}

/// Per-thread tracker of live naked oops (`UnhandledOops`).
#[derive(Debug, Default)]
pub struct UnhandledOops {
    thread_id: u64,
    level: i32,
    oop_list: Vec<UnhandledOopEntry>,
    cleared_count: usize,
}

impl UnhandledOops {
    pub fn new(thread_id: u64) -> Self {
        Self {
            thread_id,
            level: 0,
            oop_list: Vec::with_capacity(16),
            cleared_count: 0,
        }
    }

    #[inline]
    pub fn thread_id(&self) -> u64 {
        self.thread_id
    }

    #[inline]
    pub fn level(&self) -> i32 {
        self.level
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.oop_list.len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.oop_list.is_empty()
    }

    /// Registers a stack-local `oop` address (`register_unhandled_oop`).
    pub fn register_unhandled_oop(&mut self, oop_ptr: usize) {
        self.oop_list.push(UnhandledOopEntry::new(oop_ptr));
        self.level += 1;
    }

    /// Unregisters a stack-local `oop` address when it leaves scope (`unregister_unhandled_oop`).
    pub fn unregister_unhandled_oop(&mut self, oop_ptr: usize) -> bool {
        if let Some(pos) = self.oop_list.iter().rposition(|e| e.matches(oop_ptr)) {
            self.oop_list.remove(pos);
            self.level = (self.level - 1).max(0);
            true
        } else {
            false
        }
    }

    /// Marks `oop_ptr` as explicitly safe across GC (`allow_unhandled_oop`).
    pub fn allow_unhandled_oop(&mut self, oop_ptr: usize) -> bool {
        if let Some(entry) = self.oop_list.iter_mut().rev().find(|e| e.matches(oop_ptr)) {
            entry.ok_for_gc = true;
            true
        } else {
            false
        }
    }

    /// Simulates safepoint zapping of all non-whitelisted naked oops (`clear_unhandled_oops`),
    /// returning the list of poisoned slot addresses.
    pub fn clear_unhandled_oops(&mut self) -> Vec<usize> {
        let mut zapped = Vec::new();
        for entry in &self.oop_list {
            if !entry.ok_for_gc {
                zapped.push(entry.oop_ptr);
            }
        }
        self.cleared_count += zapped.len();
        zapped
    }

    #[inline]
    pub fn cleared_count(&self) -> usize {
        self.cleared_count
    }
}
