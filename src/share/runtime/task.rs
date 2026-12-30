/*
 * Port of OpenJDK 25 HotSpot PeriodicTask (share/runtime/task.hpp / task.cpp)
 *
 * Manages periodic background VM tasks (`max_tasks = 10`, interval granularity
 * 10ms, range [10ms, 10000ms]) driven by `WatcherThread::real_time_tick`.
 */

use parking_lot::Mutex;
use std::sync::{Arc, OnceLock};

pub trait PeriodicTaskCallback: Send + Sync {
    fn task(&self);
}

impl<F: Fn() + Send + Sync> PeriodicTaskCallback for F {
    fn task(&self) {
        self();
    }
}

pub struct PeriodicTaskEntry {
    id: u64,
    counter: i32,
    interval: i32,
    callback: Arc<dyn PeriodicTaskCallback>,
}

/// HotSpot `PeriodicTask` scheduler registry.
pub struct PeriodicTask {
    tasks: Mutex<Vec<PeriodicTaskEntry>>,
    next_id: Mutex<u64>,
}

static PERIODIC_TASK_REGISTRY: OnceLock<PeriodicTask> = OnceLock::new();

impl PeriodicTask {
    pub const MAX_TASKS: usize = 10;
    pub const INTERVAL_GRAN: i32 = 10;
    pub const MIN_INTERVAL: i32 = 10;
    pub const MAX_INTERVAL: i32 = 10000;

    fn new() -> Self {
        Self {
            tasks: Mutex::new(Vec::new()),
            next_id: Mutex::new(1),
        }
    }

    pub fn global() -> &'static Self {
        PERIODIC_TASK_REGISTRY.get_or_init(Self::new)
    }

    /// Enrolls a periodic task with `interval_ms` (clamped/aligned to HotSpot bounds).
    /// Returns the enrolled task ID, or `None` if `MAX_TASKS` is reached.
    pub fn enroll(interval_ms: i32, callback: Arc<dyn PeriodicTaskCallback>) -> Option<u64> {
        let clamped = interval_ms.clamp(Self::MIN_INTERVAL, Self::MAX_INTERVAL);
        let reg = Self::global();
        let mut tasks = reg.tasks.lock();
        if tasks.len() >= Self::MAX_TASKS {
            return None;
        }
        let mut next_id = reg.next_id.lock();
        let id = *next_id;
        *next_id += 1;
        tasks.push(PeriodicTaskEntry {
            id,
            counter: 0,
            interval: clamped,
            callback,
        });
        Some(id)
    }

    /// Disenrolls a periodic task by ID.
    pub fn disenroll(task_id: u64) -> bool {
        let mut tasks = Self::global().tasks.lock();
        if let Some(pos) = tasks.iter().position(|t| t.id == task_id) {
            tasks.remove(pos);
            true
        } else {
            false
        }
    }

    pub fn num_tasks() -> usize {
        Self::global().tasks.lock().len()
    }

    /// Computes milliseconds until the next periodic task fires.
    pub fn time_to_wait() -> i32 {
        let tasks = Self::global().tasks.lock();
        if tasks.is_empty() {
            return 0;
        }
        let mut delay = Self::MAX_INTERVAL;
        for t in tasks.iter() {
            let remaining = (t.interval - t.counter).max(0);
            if remaining < delay {
                delay = remaining;
            }
        }
        delay
    }

    /// Advances all enrolled tasks by `delay_time` ms and invokes any due callbacks.
    pub fn real_time_tick(delay_time: i32) {
        let mut to_run: Vec<Arc<dyn PeriodicTaskCallback>> = Vec::new();
        {
            let mut tasks = Self::global().tasks.lock();
            for t in tasks.iter_mut() {
                let tmp = (t.counter as i64) + (delay_time as i64);
                if tmp >= (t.interval as i64) {
                    t.counter = 0;
                    to_run.push(Arc::clone(&t.callback));
                } else {
                    t.counter += delay_time;
                }
            }
        }
        for cb in to_run {
            cb.task();
        }
    }
}
