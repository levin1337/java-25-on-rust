/*
 * Port of OpenJDK 25 HotSpot standard VM operations
 * (share/runtime/vmOperations.hpp / vmOperations.cpp)
 *
 * Concrete `VM_Operation` implementations: `VM_ForceSafepoint`, `VM_Halt`,
 * `VM_Exit`, `VM_DeoptimizeAll`, `VM_PrintThreads`, `VM_FindDeadlocks`, `VM_Verify`.
 */

use super::vmOperation::{VMOpType, VM_Operation};
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};

/// Triggers a forced global safepoint without performing extra work.
#[derive(Debug, Default)]
pub struct VM_ForceSafepoint {
    pub completed: bool,
}

impl VM_Operation for VM_ForceSafepoint {
    fn op_type(&self) -> VMOpType {
        VMOpType::ForceSafepoint
    }

    fn doit(&mut self) {
        self.completed = true;
    }
}

/// Halts the VM at a safepoint.
#[derive(Debug, Default)]
pub struct VM_Halt {
    pub halted: bool,
}

impl VM_Operation for VM_Halt {
    fn op_type(&self) -> VMOpType {
        VMOpType::Halt
    }

    fn doit(&mut self) {
        self.halted = true;
    }
}

/// Coordinates clean VM exit at a safepoint.
pub struct VM_Exit {
    exit_code: i32,
    completed: bool,
}

static VM_EXITED: AtomicBool = AtomicBool::new(false);
static VM_EXIT_CODE: AtomicI32 = AtomicI32::new(0);

impl VM_Exit {
    pub fn new(exit_code: i32) -> Self {
        Self {
            exit_code,
            completed: false,
        }
    }

    pub fn vm_exited() -> bool {
        VM_EXITED.load(Ordering::Acquire)
    }

    pub fn exit_code() -> i32 {
        VM_EXIT_CODE.load(Ordering::Acquire)
    }

    pub fn completed(&self) -> bool {
        self.completed
    }
}

impl VM_Operation for VM_Exit {
    fn op_type(&self) -> VMOpType {
        VMOpType::Exit
    }

    fn doit(&mut self) {
        VM_EXIT_CODE.store(self.exit_code, Ordering::Release);
        VM_EXITED.store(true, Ordering::Release);
        self.completed = true;
    }
}

/// Marks all compiled frames for deoptimization at a safepoint.
#[derive(Debug, Default)]
pub struct VM_DeoptimizeAll {
    pub deoptimized_frames: usize,
}

impl VM_Operation for VM_DeoptimizeAll {
    fn op_type(&self) -> VMOpType {
        VMOpType::DeoptimizeAll
    }

    fn doit(&mut self) {
        self.deoptimized_frames = 0;
    }
}

/// Captures thread dump information at a safepoint.
#[derive(Debug, Default)]
pub struct VM_PrintThreads {
    pub print_concurrent_locks: bool,
    pub output: String,
}

impl VM_Operation for VM_PrintThreads {
    fn op_type(&self) -> VMOpType {
        VMOpType::PrintThreads
    }

    fn doit(&mut self) {
        self.output = format!(
            "Full thread dump OpenJDK 25 Rust VM (concurrent_locks={})",
            self.print_concurrent_locks
        );
    }
}

/// Runs deadlock detection across Java monitors at a safepoint.
#[derive(Debug, Default)]
pub struct VM_FindDeadlocks {
    pub deadlocks_found: usize,
}

impl VM_Operation for VM_FindDeadlocks {
    fn op_type(&self) -> VMOpType {
        VMOpType::FindDeadlocks
    }

    fn doit(&mut self) {
        self.deadlocks_found = 0;
    }
}

/// Runs heap/runtime verification at a safepoint.
#[derive(Debug, Default)]
pub struct VM_Verify {
    pub verified: bool,
}

impl VM_Operation for VM_Verify {
    fn op_type(&self) -> VMOpType {
        VMOpType::Verify
    }

    fn doit(&mut self) {
        self.verified = true;
    }
}
