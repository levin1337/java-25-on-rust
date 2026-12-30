/*
 * Port of OpenJDK 25 HotSpot safepointVerifiers
 * (share/runtime/safepointVerifiers.hpp / safepointVerifiers.cpp)
 *
 * Scoped RAII verifiers (`NoSafepointVerifier`, `PauseNoSafepointVerifier`,
 * `NoAllocVerifier`, `NoGCVerifier`) that enforce safepoint/GC invariants.
 */

use super::safepoint::SafepointSynchronize;
use std::cell::Cell;

thread_local! {
    static NO_SAFEPOINT_DEPTH: Cell<usize> = const { Cell::new(0) };
    static NO_ALLOC_DEPTH: Cell<usize> = const { Cell::new(0) };
}

/// RAII guard asserting that no safepoint occurs while it is in scope.
pub struct NoSafepointVerifier {
    active: bool,
    start_safepoint_counter: u64,
}

impl NoSafepointVerifier {
    pub fn new(activate: bool) -> Self {
        let counter = SafepointSynchronize::global().safepoint_counter();
        if activate {
            NO_SAFEPOINT_DEPTH.with(|d| d.set(d.get() + 1));
        }
        Self {
            active: activate,
            start_safepoint_counter: counter,
        }
    }

    pub fn is_active() -> bool {
        NO_SAFEPOINT_DEPTH.with(|d| d.get() > 0)
    }
}

impl Drop for NoSafepointVerifier {
    fn drop(&mut self) {
        if self.active {
            NO_SAFEPOINT_DEPTH.with(|d| d.set(d.get().saturating_sub(1)));
            let end_counter = SafepointSynchronize::global().safepoint_counter();
            debug_assert_eq!(
                self.start_safepoint_counter, end_counter,
                "Possible safepoint reached by thread that does not allow it"
            );
        }
    }
}

/// Temporarily suspends an active `NoSafepointVerifier` in the current scope.
pub struct PauseNoSafepointVerifier {
    saved_depth: usize,
}

impl PauseNoSafepointVerifier {
    pub fn new() -> Self {
        let saved_depth = NO_SAFEPOINT_DEPTH.with(|d| {
            let cur = d.get();
            d.set(0);
            cur
        });
        Self { saved_depth }
    }
}

impl Default for PauseNoSafepointVerifier {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for PauseNoSafepointVerifier {
    fn drop(&mut self) {
        NO_SAFEPOINT_DEPTH.with(|d| d.set(self.saved_depth));
    }
}

/// RAII guard asserting that no Java heap allocations occur in the current scope.
pub struct NoAllocVerifier {
    active: bool,
}

impl NoAllocVerifier {
    pub fn new() -> Self {
        NO_ALLOC_DEPTH.with(|d| d.set(d.get() + 1));
        Self { active: true }
    }

    pub fn is_active() -> bool {
        NO_ALLOC_DEPTH.with(|d| d.get() > 0)
    }
}

impl Default for NoAllocVerifier {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for NoAllocVerifier {
    fn drop(&mut self) {
        if self.active {
            NO_ALLOC_DEPTH.with(|d| d.set(d.get().saturating_sub(1)));
        }
    }
}

/// Alias mirroring HotSpot's `NoGCVerifier`.
pub type NoGCVerifier = NoSafepointVerifier;
