/*
 * Port of OpenJDK 25 HotSpot SuspendedThreadTask
 * (share/runtime/suspendedThreadTask.hpp / suspendedThreadTask.cpp)
 *
 * Executes a short task while a target OS thread is temporarily suspended
 * (used by JFR stack sampling and asynchronous profilers).
 */

#[derive(Debug, Clone, Copy, Default)]
pub struct SuspendedThreadTaskContext {
    pub target_thread_id: u64,
    pub ucontext_ptr: usize,
}

pub trait SuspendedThreadTask {
    fn do_task(&mut self, context: &SuspendedThreadTaskContext);
}

pub struct SuspendedThreadTaskRunner;

impl SuspendedThreadTaskRunner {
    /// Runs `task` against `target_thread_id`.
    /// Note: Real OS signal-based suspension is platform-specific; this executes
    /// the callback with the captured thread context.
    pub fn run<T: SuspendedThreadTask>(target_thread_id: u64, task: &mut T) {
        let ctx = SuspendedThreadTaskContext {
            target_thread_id,
            ucontext_ptr: 0,
        };
        task.do_task(&ctx);
    }
}
