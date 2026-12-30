/*
 * Port of OpenJDK 25 HotSpot VMThread
 * (share/runtime/vmThread.hpp / vmThread.cpp)
 *
 * Singleton VM execution thread that serializes `VM_Operation` execution,
 * coordinates Stop-The-World safepoint entry/exit via `SafepointSynchronize`,
 * and tracks VM operation timeout/statistics.
 */

use super::nonJavaThread::NamedThread;
use super::safepoint::SafepointSynchronize;
use super::vmOperation::{VMOpType, VM_Operation};
use parking_lot::Mutex;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::OnceLock;
use std::time::Instant;

/// Periodic timeout watchdog mirroring `VMOperationTimeoutTask`.
pub struct VMOperationTimeoutTask {
    armed: AtomicBool,
    arm_time_ms: AtomicU64,
    op_name: Mutex<Option<&'static str>>,
}

impl VMOperationTimeoutTask {
    pub fn new() -> Self {
        Self {
            armed: AtomicBool::new(false),
            arm_time_ms: AtomicU64::new(0),
            op_name: Mutex::new(None),
        }
    }

    pub fn is_armed(&self) -> bool {
        self.armed.load(Ordering::Acquire)
    }

    pub fn arm(&self, vm_op_name: &'static str, now_ms: u64) {
        *self.op_name.lock() = Some(vm_op_name);
        self.arm_time_ms.store(now_ms, Ordering::Release);
        self.armed.store(true, Ordering::Release);
    }

    pub fn disarm(&self) {
        self.armed.store(false, Ordering::Release);
        *self.op_name.lock() = None;
    }
}

impl Default for VMOperationTimeoutTask {
    fn default() -> Self {
        Self::new()
    }
}

/// Singleton HotSpot `VMThread` coordinating safepoint & non-safepoint `VM_Operation`s.
pub struct VMThread {
    _thread: NamedThread,
    is_running: AtomicBool,
    should_terminate: AtomicBool,
    terminated: AtomicBool,
    exec_lock: Mutex<()>,
    current_op: Mutex<Option<VMOpType>>,
    queued_ops: Mutex<VecDeque<Box<dyn VM_Operation>>>,
    total_ops_executed: AtomicU64,
    accumulated_op_time_ns: AtomicU64,
    timeout_task: VMOperationTimeoutTask,
}

static GLOBAL_VM_THREAD: OnceLock<VMThread> = OnceLock::new();

impl VMThread {
    fn new() -> Self {
        Self {
            _thread: NamedThread::new("VM Thread", false),
            is_running: AtomicBool::new(true),
            should_terminate: AtomicBool::new(false),
            terminated: AtomicBool::new(false),
            exec_lock: Mutex::new(()),
            current_op: Mutex::new(None),
            queued_ops: Mutex::new(VecDeque::new()),
            total_ops_executed: AtomicU64::new(0),
            accumulated_op_time_ns: AtomicU64::new(0),
            timeout_task: VMOperationTimeoutTask::new(),
        }
    }

    pub fn vm_thread() -> &'static Self {
        GLOBAL_VM_THREAD.get_or_init(Self::new)
    }

    pub fn create() {
        let vm = Self::vm_thread();
        vm.is_running.store(true, Ordering::Release);
        vm.should_terminate.store(false, Ordering::Release);
        vm.terminated.store(false, Ordering::Release);
    }

    pub fn is_running(&self) -> bool {
        self.is_running.load(Ordering::Acquire)
    }

    pub fn should_terminate() -> bool {
        Self::vm_thread().should_terminate.load(Ordering::Acquire)
    }

    pub fn is_terminated() -> bool {
        Self::vm_thread().terminated.load(Ordering::Acquire)
    }

    pub fn wait_for_vm_thread_exit() {
        let vm = Self::vm_thread();
        vm.should_terminate.store(true, Ordering::Release);
        vm.drain_queue();
        vm.is_running.store(false, Ordering::Release);
        vm.terminated.store(true, Ordering::Release);
    }

    pub fn current_vm_op_type() -> Option<VMOpType> {
        *Self::vm_thread().current_op.lock()
    }

    pub fn total_ops_executed() -> u64 {
        Self::vm_thread().total_ops_executed.load(Ordering::Relaxed)
    }

    pub fn accumulated_op_time_ns() -> u64 {
        Self::vm_thread()
            .accumulated_op_time_ns
            .load(Ordering::Relaxed)
    }

    /// Enqueues a boxed `VM_Operation` for deferred processing.
    pub fn enqueue(op: Box<dyn VM_Operation>) {
        Self::vm_thread().queued_ops.lock().push_back(op);
    }

    /// Drains and executes all queued `VM_Operation`s in FIFO order.
    pub fn drain_queue(&self) -> usize {
        let mut count = 0;
        loop {
            let next = self.queued_ops.lock().pop_front();
            match next {
                Some(mut op) => {
                    Self::execute(op.as_mut());
                    count += 1;
                }
                None => break,
            }
        }
        count
    }

    /// Executes a `VM_Operation` following HotSpot's prologue -> safepoint/doit -> epilogue protocol.
    pub fn execute<T: VM_Operation + ?Sized>(op: &mut T) {
        if !op.doit_prologue() {
            return;
        }

        let vm = Self::vm_thread();
        let start = Instant::now();
        {
            let _guard = vm.exec_lock.lock();
            *vm.current_op.lock() = Some(op.op_type());
            vm.timeout_task.arm(op.name(), 0);

            if op.evaluate_at_safepoint() {
                let sp = SafepointSynchronize::global();
                let already_at_safepoint = sp.is_at_safepoint();
                if !already_at_safepoint {
                    let _ = sp.begin();
                }
                op.doit();
                if !already_at_safepoint {
                    sp.end();
                }
            } else {
                op.doit();
            }

            vm.timeout_task.disarm();
            *vm.current_op.lock() = None;
            vm.total_ops_executed.fetch_add(1, Ordering::Relaxed);
            vm.accumulated_op_time_ns
                .fetch_add(start.elapsed().as_nanos() as u64, Ordering::Relaxed);
        }

        op.doit_epilogue();
    }
}
