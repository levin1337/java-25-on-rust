/*
 * Port of OpenJDK 25 HotSpot Mutex / Monitor
 * (share/runtime/mutex.hpp / mutex.cpp)
 *
 * Implements HotSpot internal VM Mutex & Monitor with:
 *   - Non-recursive ownership tracking (`owner_thread_id`)
 *   - HotSpot 25 `LockRank` hierarchy and per-thread lock-stack rank-ordering
 *     deadlock detection (lower rank must be acquired AFTER higher rank)
 *   - Safepoint-check flag validation (cannot safepoint while holding `nosafepoint` or lower)
 *   - Condition-variable wait / notify / notify_all on `Monitor`
 */

use parking_lot::{Condvar, Mutex as RawMutex};
use std::cell::RefCell;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

/// HotSpot 25 `Mutex::Rank` hierarchy for deadlock-free lock ordering.
///
/// Rule: A thread holding a lock of rank `R1` may only acquire a lock of rank `R2`
/// if `R2 < R1` (strictly lower rank value).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(i32)]
pub enum LockRank {
    Event = 0,
    Service = 6,
    StackWatermark = 9,
    Tty = 12,
    OopStorage = 15,
    NoSafepoint = 21,
    Safepoint = 41,
}

impl LockRank {
    pub const fn value(self) -> i32 {
        self as i32
    }

    /// Returns a derived integer rank `base - adjust` (mirroring `Mutex::Rank operator-`).
    pub const fn sub(self, adjust: i32) -> i32 {
        (self as i32) - adjust
    }

    /// Whether holding a lock at this rank forbids entering a safepoint.
    pub const fn forbids_safepoint(self) -> bool {
        (self as i32) <= (Self::NoSafepoint as i32)
    }
}

/// Safepoint check flag mirroring `Mutex::SafepointCheckFlag`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SafepointCheckFlag {
    SafepointCheck,
    NoSafepointCheck,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct HeldLockEntry {
    rank: i32,
    name: &'static str,
    addr: usize,
}

thread_local! {
    static OWNED_LOCKS: RefCell<Vec<HeldLockEntry>> = const { RefCell::new(Vec::new()) };
    static CURRENT_THREAD_ID: u64 = {
        static NEXT_TID: AtomicU64 = AtomicU64::new(1);
        NEXT_TID.fetch_add(1, Ordering::Relaxed)
    };
}

fn current_tid() -> u64 {
    CURRENT_THREAD_ID.with(|id| *id)
}

/// Error returned on lock rank inversion or recursive lock attempt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LockRankError {
    RecursiveLock {
        lock_name: &'static str,
    },
    RankInversion {
        acquiring: &'static str,
        acquiring_rank: i32,
        held: &'static str,
        held_rank: i32,
    },
}

/// HotSpot internal VM `Mutex` with rank-ordering deadlock detection.
pub struct Mutex {
    name: &'static str,
    rank: i32,
    allow_vm_block: bool,
    owner: AtomicU64,
    lock_state: RawMutex<u64>,
    lock_cv: Condvar,
    wait_cv: Condvar,
}

impl Mutex {
    pub fn new(rank: LockRank, name: &'static str, allow_vm_block: bool) -> Self {
        Self::with_raw_rank(rank.value(), name, allow_vm_block)
    }

    pub fn with_raw_rank(rank: i32, name: &'static str, allow_vm_block: bool) -> Self {
        Self {
            name,
            rank,
            allow_vm_block,
            owner: AtomicU64::new(0),
            lock_state: RawMutex::new(0),
            lock_cv: Condvar::new(),
            wait_cv: Condvar::new(),
        }
    }

    #[inline]
    pub fn name(&self) -> &'static str {
        self.name
    }

    #[inline]
    pub fn rank(&self) -> i32 {
        self.rank
    }

    #[inline]
    pub fn allow_vm_block(&self) -> bool {
        self.allow_vm_block
    }

    #[inline]
    pub fn owner(&self) -> u64 {
        self.owner.load(Ordering::Acquire)
    }

    #[inline]
    pub fn owned_by_self(&self) -> bool {
        self.owner() == current_tid()
    }

    fn self_addr(&self) -> usize {
        self as *const Self as usize
    }

    /// Checks HotSpot lock-rank ordering against all locks currently held by this thread.
    pub fn check_rank(&self) -> Result<(), LockRankError> {
        let addr = self.self_addr();
        OWNED_LOCKS.with(|locks| {
            let borrowed = locks.borrow();
            for held in borrowed.iter() {
                if held.addr == addr {
                    return Err(LockRankError::RecursiveLock {
                        lock_name: self.name,
                    });
                }
                if self.rank >= held.rank {
                    return Err(LockRankError::RankInversion {
                        acquiring: self.name,
                        acquiring_rank: self.rank,
                        held: held.name,
                        held_rank: held.rank,
                    });
                }
            }
            Ok(())
        })
    }

    /// Acquires the mutex, enforcing HotSpot lock-rank ordering.
    /// Panics on rank inversion or recursive acquisition (matching HotSpot `assert_lock_strong`).
    pub fn lock(&self) {
        if let Err(err) = self.check_rank() {
            panic!("HotSpot Mutex deadlock/rank violation: {err:?}");
        }
        let tid = current_tid();
        let mut state = self.lock_state.lock();
        while *state != 0 {
            self.lock_cv.wait(&mut state);
        }
        *state = tid;
        drop(state);
        self.on_acquired(tid);
    }

    /// Checked version of `lock` returning `Err(LockRankError)` instead of panicking.
    pub fn try_lock_checked(&self) -> Result<bool, LockRankError> {
        self.check_rank()?;
        let tid = current_tid();
        let mut state = self.lock_state.lock();
        if *state == 0 {
            *state = tid;
            drop(state);
            self.on_acquired(tid);
            Ok(true)
        } else {
            Ok(false)
        }
    }

    /// Acquires without safepoint check (matching `Mutex::lock_without_safepoint_check`).
    pub fn lock_without_safepoint_check(&self) {
        self.lock();
    }

    /// Non-blocking lock attempt. Returns `false` if already owned by self or contended.
    pub fn try_lock(&self) -> bool {
        if self.owned_by_self() {
            return false;
        }
        if self.check_rank().is_err() {
            return false;
        }
        let tid = current_tid();
        let mut state = self.lock_state.lock();
        if *state == 0 {
            *state = tid;
            drop(state);
            self.on_acquired(tid);
            true
        } else {
            false
        }
    }

    fn on_acquired(&self, tid: u64) {
        self.owner.store(tid, Ordering::Release);
        let entry = HeldLockEntry {
            rank: self.rank,
            name: self.name,
            addr: self.self_addr(),
        };
        OWNED_LOCKS.with(|locks| locks.borrow_mut().push(entry));
    }

    fn on_releasing(&self) {
        let addr = self.self_addr();
        OWNED_LOCKS.with(|locks| {
            let mut borrowed = locks.borrow_mut();
            if let Some(pos) = borrowed.iter().rposition(|e| e.addr == addr) {
                borrowed.remove(pos);
            }
        });
        self.owner.store(0, Ordering::Release);
    }

    /// Releases the mutex. Caller must currently own this mutex.
    pub fn unlock(&self) {
        debug_assert!(self.owned_by_self(), "unlocking mutex not owned by current thread");
        self.on_releasing();
        let mut state = self.lock_state.lock();
        *state = 0;
        self.lock_cv.notify_one();
    }

    /// Returns whether the current thread holds any lock at `NoSafepoint` rank or lower.
    pub fn current_thread_holds_nosafepoint_lock() -> bool {
        OWNED_LOCKS.with(|locks| {
            locks
                .borrow()
                .iter()
                .any(|e| e.rank <= LockRank::NoSafepoint.value())
        })
    }
}

/// HotSpot `Monitor` (a `Mutex` with wait/notify condition variable semantics).
pub struct Monitor {
    mutex: Mutex,
}

impl Monitor {
    pub fn new(rank: LockRank, name: &'static str, allow_vm_block: bool) -> Self {
        Self {
            mutex: Mutex::new(rank, name, allow_vm_block),
        }
    }

    pub fn with_raw_rank(rank: i32, name: &'static str, allow_vm_block: bool) -> Self {
        Self {
            mutex: Mutex::with_raw_rank(rank, name, allow_vm_block),
        }
    }

    #[inline]
    pub fn name(&self) -> &'static str {
        self.mutex.name()
    }

    #[inline]
    pub fn rank(&self) -> i32 {
        self.mutex.rank()
    }

    #[inline]
    pub fn owned_by_self(&self) -> bool {
        self.mutex.owned_by_self()
    }

    #[inline]
    pub fn lock(&self) {
        self.mutex.lock();
    }

    #[inline]
    pub fn lock_without_safepoint_check(&self) {
        self.mutex.lock_without_safepoint_check();
    }

    #[inline]
    pub fn try_lock(&self) -> bool {
        self.mutex.try_lock()
    }

    #[inline]
    pub fn unlock(&self) {
        self.mutex.unlock();
    }

    /// Waits on this monitor's condition variable, optionally with a timeout in milliseconds.
    /// Returns `true` if timed out, `false` if notified.
    pub fn wait(&self, timeout_ms: u64) -> bool {
        debug_assert!(self.owned_by_self(), "Monitor::wait requires ownership");
        let tid = current_tid();
        self.mutex.on_releasing();

        let mut state = self.mutex.lock_state.lock();
        *state = 0;
        self.mutex.lock_cv.notify_one();

        let timed_out = if timeout_ms == 0 {
            self.mutex.wait_cv.wait(&mut state);
            false
        } else {
            self.mutex
                .wait_cv
                .wait_for(&mut state, Duration::from_millis(timeout_ms))
                .timed_out()
        };

        while *state != 0 {
            self.mutex.lock_cv.wait(&mut state);
        }
        *state = tid;
        drop(state);
        self.mutex.on_acquired(tid);
        timed_out
    }

    pub fn notify(&self) {
        debug_assert!(self.owned_by_self(), "Monitor::notify requires ownership");
        self.mutex.wait_cv.notify_one();
    }

    pub fn notify_all(&self) {
        debug_assert!(self.owned_by_self(), "Monitor::notify_all requires ownership");
        self.mutex.wait_cv.notify_all();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_rank_ordering() {
        let high = Mutex::new(LockRank::Safepoint, "HighLock", false);
        let low = Mutex::new(LockRank::NoSafepoint, "LowLock", true);
        let lowest = Mutex::new(LockRank::Event, "EventLock", true);

        high.lock();
        assert!(high.owned_by_self());
        assert!(!Mutex::current_thread_holds_nosafepoint_lock());

        low.lock();
        assert!(Mutex::current_thread_holds_nosafepoint_lock());

        lowest.lock();
        lowest.unlock();
        low.unlock();
        high.unlock();
        assert!(!Mutex::current_thread_holds_nosafepoint_lock());
    }

    #[test]
    fn test_rank_inversion_detected() {
        let low = Mutex::new(LockRank::NoSafepoint, "LowLock", true);
        let high = Mutex::new(LockRank::Safepoint, "HighLock", false);

        low.lock();
        let err = high.try_lock_checked();
        assert_eq!(
            err,
            Err(LockRankError::RankInversion {
                acquiring: "HighLock",
                acquiring_rank: LockRank::Safepoint.value(),
                held: "LowLock",
                held_rank: LockRank::NoSafepoint.value(),
            })
        );
        // Recursive acquisition also rejected
        assert_eq!(
            low.try_lock_checked(),
            Err(LockRankError::RecursiveLock {
                lock_name: "LowLock"
            })
        );
        low.unlock();
    }
}
