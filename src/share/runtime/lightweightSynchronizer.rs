/*
 * Port of OpenJDK 25 HotSpot LightweightSynchronizer
 * (share/runtime/lightweightSynchronizer.hpp / lightweightSynchronizer.cpp)
 *
 * Implements Java 25's lightweight locking protocol:
 *   1. Fast uncontended enter/exit via per-thread `LockStack` + object lock state.
 *   2. Recursive enter/exit directly on `LockStack`.
 *   3. Automatic inflation to an `ObjectMonitor` on contention, `LockStack`
 *      overflow (`ensure_lock_stack_space`), or explicit `inflate_*` calls.
 *   4. Monitor deflation back to unlocked state when idle.
 */

use super::basicLock::BasicLock;
use super::lockStack::LockStack;
use super::objectMonitor::ObjectMonitor;
use parking_lot::Mutex;
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

/// Cause of monitor inflation (matches `ObjectSynchronizer::InflateCause`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InflateCause {
    MonitorEnter,
    Wait,
    Notify,
    HashCode,
    Jvmti,
    LockStackFull,
}

/// Logical header lock state for an object under `LM_LIGHTWEIGHT`.
#[derive(Clone)]
enum ObjectLockState {
    Unlocked,
    FastLocked { owner_thread_id: u64 },
    Inflated(Arc<ObjectMonitor>),
}

/// Global lightweight synchronizer table coordinating object lock states and inflated monitors.
struct LightweightTable {
    states: HashMap<usize, ObjectLockState>,
    monitors: HashMap<usize, Arc<ObjectMonitor>>,
    deflated_count: u64,
}

impl LightweightTable {
    fn new() -> Self {
        Self {
            states: HashMap::new(),
            monitors: HashMap::new(),
            deflated_count: 0,
        }
    }
}

static GLOBAL_LIGHTWEIGHT_TABLE: OnceLock<Mutex<LightweightTable>> = OnceLock::new();

fn table() -> &'static Mutex<LightweightTable> {
    GLOBAL_LIGHTWEIGHT_TABLE.get_or_init(|| Mutex::new(LightweightTable::new()))
}

pub struct LightweightSynchronizer;

impl LightweightSynchronizer {
    pub fn initialize() {
        let _ = table();
    }

    /// Ensures the thread's `LockStack` has at least one free slot by inflating
    /// the oldest (`bottom`) entry if the stack is full.
    pub fn ensure_lock_stack_space(lock_stack: &mut LockStack) {
        if lock_stack.is_full() {
            if let Some(oldest_obj) = lock_stack.bottom() {
                let _ = Self::inflate_fast_locked_object(
                    oldest_obj,
                    InflateCause::LockStackFull,
                    lock_stack,
                );
            }
        }
    }

    /// Fast-path enter: succeeds without creating an `ObjectMonitor` if the object
    /// is unlocked or already fast-locked by `lock_stack.owner_thread_id`.
    pub fn fast_lock_try_enter(obj: usize, lock_stack: &mut LockStack) -> bool {
        if lock_stack.is_full() {
            return false;
        }
        if lock_stack.try_recursive_enter(obj) {
            return true;
        }

        let tid = lock_stack.owner_thread_id();
        let mut guard = table().lock();
        match guard.states.get(&obj) {
            None | Some(ObjectLockState::Unlocked) => {
                guard
                    .states
                    .insert(obj, ObjectLockState::FastLocked { owner_thread_id: tid });
                lock_stack.push(obj)
            }
            Some(ObjectLockState::FastLocked { owner_thread_id }) if *owner_thread_id == tid => {
                lock_stack.push(obj)
            }
            _ => false,
        }
    }

    /// Full lightweight enter: tries fast lock first, otherwise inflates to `ObjectMonitor`
    /// and acquires the inflated monitor.
    pub fn enter(obj: usize, lock: &BasicLock, lock_stack: &mut LockStack) -> Arc<ObjectMonitor> {
        Self::ensure_lock_stack_space(lock_stack);
        if Self::fast_lock_try_enter(obj, lock_stack) {
            lock.clear_object_monitor_cache();
            // Return an existing monitor if one is in the table, or a lightweight proxy monitor
            // only if caller inspects it; fast-locked objects remain uninflated in `table`.
            return Arc::new(ObjectMonitor::new(obj));
        }
        Self::inflate_and_enter(obj, lock, InflateCause::MonitorEnter, lock_stack)
    }

    /// Quick enter attempt (non-blocking). Returns `true` if lock acquired.
    pub fn quick_enter(obj: usize, lock: &BasicLock, lock_stack: &mut LockStack) -> bool {
        if Self::fast_lock_try_enter(obj, lock_stack) {
            lock.clear_object_monitor_cache();
            return true;
        }
        let monitor = {
            let guard = table().lock();
            guard.monitors.get(&obj).cloned()
        };
        if let Some(mon) = monitor {
            if mon.try_enter(lock_stack.owner_thread_id()) {
                lock.set_object_monitor_cache(obj);
                return true;
            }
        }
        false
    }

    /// Exits a lock acquired via `enter` / `fast_lock_try_enter`.
    pub fn exit(obj: usize, lock: &BasicLock, lock_stack: &mut LockStack) -> Result<(), &'static str> {
        // Fast recursive exit
        if lock_stack.try_recursive_exit(obj) {
            return Ok(());
        }

        let tid = lock_stack.owner_thread_id();

        // Check if fast-locked on this thread's LockStack
        if lock_stack.contains(obj) {
            lock_stack.remove_one(obj);
            if !lock_stack.contains(obj) {
                let mut guard = table().lock();
                if matches!(
                    guard.states.get(&obj),
                    Some(ObjectLockState::FastLocked { owner_thread_id }) if *owner_thread_id == tid
                ) {
                    guard.states.insert(obj, ObjectLockState::Unlocked);
                }
            }
            lock.clear_object_monitor_cache();
            return Ok(());
        }

        // Inflated monitor exit path
        let monitor = {
            let guard = table().lock();
            guard.monitors.get(&obj).cloned()
        };
        if let Some(mon) = monitor {
            mon.exit(tid)?;
            lock.clear_object_monitor_cache();
            Ok(())
        } else {
            Err("IllegalMonitorStateException")
        }
    }

    /// Inflates a fast-locked object owned by `lock_stack` into an `ObjectMonitor`,
    /// transferring its recursion depth from `lock_stack` to the monitor.
    pub fn inflate_fast_locked_object(
        obj: usize,
        _cause: InflateCause,
        lock_stack: &mut LockStack,
    ) -> Arc<ObjectMonitor> {
        let tid = lock_stack.owner_thread_id();
        let recursions = lock_stack.remove(obj);

        let monitor = {
            let mut guard = table().lock();
            let mon = guard
                .monitors
                .entry(obj)
                .or_insert_with(|| Arc::new(ObjectMonitor::new(obj)))
                .clone();
            guard
                .states
                .insert(obj, ObjectLockState::Inflated(Arc::clone(&mon)));
            mon
        };

        // Transfer ownership & recursion count to the inflated monitor
        for _ in 0..recursions {
            let _ = monitor.try_enter(tid);
        }
        monitor
    }

    /// Inflates `obj` into an `ObjectMonitor` and enters it on behalf of `lock_stack`'s thread.
    pub fn inflate_and_enter(
        obj: usize,
        lock: &BasicLock,
        cause: InflateCause,
        lock_stack: &mut LockStack,
    ) -> Arc<ObjectMonitor> {
        let tid = lock_stack.owner_thread_id();
        let monitor = if lock_stack.contains(obj) {
            Self::inflate_fast_locked_object(obj, cause, lock_stack)
        } else {
            let mut guard = table().lock();
            let mon = guard
                .monitors
                .entry(obj)
                .or_insert_with(|| Arc::new(ObjectMonitor::new(obj)))
                .clone();
            guard
                .states
                .insert(obj, ObjectLockState::Inflated(Arc::clone(&mon)));
            mon
        };

        let _ = monitor.try_enter(tid);
        lock.set_object_monitor_cache(obj);
        monitor
    }

    /// Looks up an inflated monitor from the lightweight monitor table.
    pub fn get_monitor_from_table(obj: usize) -> Option<Arc<ObjectMonitor>> {
        table().lock().monitors.get(&obj).cloned()
    }

    /// Deflates an idle inflated monitor and removes it from the table.
    pub fn deflate_monitor(obj: usize) -> bool {
        let mut guard = table().lock();
        if let Some(mon) = guard.monitors.get(&obj) {
            if !mon.is_locked() {
                guard.monitors.remove(&obj);
                guard.states.insert(obj, ObjectLockState::Unlocked);
                guard.deflated_count += 1;
                return true;
            }
        }
        false
    }

    /// Returns count of currently inflated monitors in the table.
    pub fn inflated_monitor_count() -> usize {
        table().lock().monitors.len()
    }

    /// Returns total number of monitors deflated so far.
    pub fn deflated_monitor_count() -> u64 {
        table().lock().deflated_count
    }

    /// Deflates all idle monitors up to `max_deflate`, returning how many were deflated.
    pub fn deflate_idle_monitors(max_deflate: usize) -> usize {
        let mut guard = table().lock();
        let idle_keys: Vec<usize> = guard
            .monitors
            .iter()
            .filter(|(_, mon)| !mon.is_locked())
            .take(max_deflate)
            .map(|(k, _)| *k)
            .collect();
        let count = idle_keys.len();
        for key in idle_keys {
            guard.monitors.remove(&key);
            guard.states.insert(key, ObjectLockState::Unlocked);
            guard.deflated_count += 1;
        }
        count
    }
}
