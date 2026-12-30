/*
 * Port of OpenJDK 25 HotSpot Thread-Local Handshakes
 * (share/runtime/handshake.hpp / handshake.cpp)
 *
 * Implements:
 *   - `HandshakeClosure` trait (sync & async closures)
 *   - `HandshakeOperation` (operation wrapper with completion counter / target tracking)
 *   - `HandshakeState` (per-JavaThread handshake queue & execution protocol)
 *   - `Handshake::execute` (single-thread and all-threads handshake execution)
 */

use parking_lot::{Condvar, Mutex};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;

/// Callback executed for a `JavaThread` while it is in a handshake-safe state.
pub trait HandshakeClosure: Send + Sync {
    fn name(&self) -> &str;
    fn is_async(&self) -> bool {
        false
    }
    fn is_suspend(&self) -> bool {
        false
    }
    fn is_async_exception(&self) -> bool {
        false
    }
    fn do_thread(&self, target_thread_id: u64);
}

/// Functional adapter for creating a `HandshakeClosure` from a Rust closure.
pub struct FnHandshakeClosure<F: Fn(u64) + Send + Sync> {
    name: String,
    is_async: bool,
    func: F,
}

impl<F: Fn(u64) + Send + Sync> FnHandshakeClosure<F> {
    pub fn new(name: impl Into<String>, func: F) -> Self {
        Self {
            name: name.into(),
            is_async: false,
            func,
        }
    }

    pub fn new_async(name: impl Into<String>, func: F) -> Self {
        Self {
            name: name.into(),
            is_async: true,
            func,
        }
    }
}

impl<F: Fn(u64) + Send + Sync> HandshakeClosure for FnHandshakeClosure<F> {
    fn name(&self) -> &str {
        &self.name
    }

    fn is_async(&self) -> bool {
        self.is_async
    }

    fn do_thread(&self, target_thread_id: u64) {
        (self.func)(target_thread_id);
    }
}

/// Pending handshake operation enqueued in one or more `HandshakeState` queues.
pub struct HandshakeOperation {
    closure: Arc<dyn HandshakeClosure>,
    pending_threads: AtomicUsize,
    completed: Mutex<bool>,
    done_cv: Condvar,
}

impl HandshakeOperation {
    pub fn new(closure: Arc<dyn HandshakeClosure>, target_count: usize) -> Arc<Self> {
        Arc::new(Self {
            closure,
            pending_threads: AtomicUsize::new(target_count),
            completed: Mutex::new(target_count == 0),
            done_cv: Condvar::new(),
        })
    }

    pub fn name(&self) -> &str {
        self.closure.name()
    }

    pub fn is_async(&self) -> bool {
        self.closure.is_async()
    }

    pub fn is_completed(&self) -> bool {
        self.pending_threads.load(Ordering::Acquire) == 0
    }

    pub fn do_handshake(&self, target_thread_id: u64) {
        self.closure.do_thread(target_thread_id);
        let prev = self.pending_threads.fetch_sub(1, Ordering::AcqRel);
        if prev == 1 {
            let mut done = self.completed.lock();
            *done = true;
            self.done_cv.notify_all();
        }
    }

    pub fn wait_until_completed(&self) {
        let mut done = self.completed.lock();
        while !*done {
            self.done_cv.wait(&mut done);
        }
    }
}

/// Per-`JavaThread` handshake state managing queued operations and suspension flags.
pub struct HandshakeState {
    handshakee_thread_id: u64,
    queue: Mutex<VecDeque<Arc<HandshakeOperation>>>,
    active_handshaker: AtomicU64,
    suspended: AtomicBool,
    async_suspend_handshake: AtomicBool,
}

impl HandshakeState {
    pub fn new(handshakee_thread_id: u64) -> Self {
        Self {
            handshakee_thread_id,
            queue: Mutex::new(VecDeque::new()),
            active_handshaker: AtomicU64::new(0),
            suspended: AtomicBool::new(false),
            async_suspend_handshake: AtomicBool::new(false),
        }
    }

    #[inline]
    pub fn handshakee_thread_id(&self) -> u64 {
        self.handshakee_thread_id
    }

    #[inline]
    pub fn has_operation(&self) -> bool {
        !self.queue.lock().is_empty()
    }

    #[inline]
    pub fn active_handshaker(&self) -> u64 {
        self.active_handshaker.load(Ordering::Acquire)
    }

    #[inline]
    pub fn is_suspended(&self) -> bool {
        self.suspended.load(Ordering::Acquire)
    }

    pub fn set_suspended(&self, val: bool) {
        self.suspended.store(val, Ordering::Release);
    }

    pub fn has_async_suspend_handshake(&self) -> bool {
        self.async_suspend_handshake.load(Ordering::Acquire)
    }

    /// Enqueues a handshake operation for this thread.
    pub fn add_operation(&self, op: Arc<HandshakeOperation>) {
        if op.closure.is_suspend() {
            self.async_suspend_handshake.store(true, Ordering::Release);
        }
        self.queue.lock().push_back(op);
    }

    /// Processes all queued handshake operations on behalf of the target thread itself.
    pub fn process_by_self(&self) -> usize {
        let mut processed = 0;
        loop {
            let next_op = self.queue.lock().pop_front();
            match next_op {
                Some(op) => {
                    self.active_handshaker
                        .store(self.handshakee_thread_id, Ordering::Release);
                    op.do_handshake(self.handshakee_thread_id);
                    self.active_handshaker.store(0, Ordering::Release);
                    processed += 1;
                }
                None => break,
            }
        }
        processed
    }

    /// Attempts to process a specific operation by an external handshaker thread
    /// while the target thread is in a handshake-safe state.
    pub fn try_process_by_handshaker(&self, handshaker_id: u64, op: &Arc<HandshakeOperation>) -> bool {
        let mut q = self.queue.lock();
        if let Some(pos) = q.iter().position(|queued| Arc::ptr_eq(queued, op)) {
            let removed = q.remove(pos).unwrap();
            drop(q);
            self.active_handshaker.store(handshaker_id, Ordering::Release);
            removed.do_handshake(self.handshakee_thread_id);
            self.active_handshaker.store(0, Ordering::Release);
            true
        } else {
            false
        }
    }
}

/// Static entry point mirroring HotSpot `Handshake::execute`.
pub struct Handshake;

impl Handshake {
    /// Executes a synchronous handshake closure on a single target `HandshakeState`.
    pub fn execute_on_target(closure: Arc<dyn HandshakeClosure>, target: &HandshakeState) {
        let op = HandshakeOperation::new(closure, 1);
        target.add_operation(Arc::clone(&op));
        // If target is already safe, execute immediately via handshaker path
        let _ = target.try_process_by_handshaker(0, &op);
        if !op.is_async() {
            op.wait_until_completed();
        }
    }

    /// Executes a handshake closure across a set of target `HandshakeState`s.
    pub fn execute_all(closure: Arc<dyn HandshakeClosure>, targets: &[&HandshakeState]) {
        if targets.is_empty() {
            return;
        }
        let op = HandshakeOperation::new(closure, targets.len());
        for target in targets {
            target.add_operation(Arc::clone(&op));
        }
        for target in targets {
            let _ = target.try_process_by_handshaker(0, &op);
        }
        if !op.is_async() {
            op.wait_until_completed();
        }
    }

    /// Enqueues an asynchronous handshake closure on `target` without blocking for completion.
    pub fn execute_async(closure: Arc<dyn HandshakeClosure>, target: &HandshakeState) {
        let op = HandshakeOperation::new(closure, 1);
        target.add_operation(op);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_handshake_execute_all_and_self_process() {
        let t1 = HandshakeState::new(101);
        let t2 = HandshakeState::new(202);
        let visited = Arc::new(Mutex::new(Vec::new()));
        let visited_clone = Arc::clone(&visited);

        let cl = Arc::new(FnHandshakeClosure::new("TestHandshake", move |tid| {
            visited_clone.lock().push(tid);
        }));

        Handshake::execute_all(cl, &[&t1, &t2]);
        let res = visited.lock().clone();
        assert_eq!(res, vec![101, 202]);
        assert!(!t1.has_operation());
        assert!(!t2.has_operation());

        // Async handshake queued and processed by target itself
        let async_hits = Arc::new(AtomicUsize::new(0));
        let async_hits_clone = Arc::clone(&async_hits);
        let async_cl = Arc::new(FnHandshakeClosure::new_async("AsyncTest", move |_| {
            async_hits_clone.fetch_add(1, Ordering::Relaxed);
        }));
        Handshake::execute_async(async_cl, &t1);
        assert!(t1.has_operation());
        assert_eq!(t1.process_by_self(), 1);
        assert_eq!(async_hits.load(Ordering::Relaxed), 1);
    }
}
