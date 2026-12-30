/*
 * Port of OpenJDK 25 HotSpot VM_Operation (share/runtime/vmOperation.hpp / vmOperation.cpp)
 *
 * Defines `VMOpType` (all OpenJDK 25 VM operation kinds) and the `VM_Operation`
 * trait & lifecycle hooks (`doit_prologue`, `doit`, `doit_epilogue`, `evaluate_at_safepoint`).
 */

/// OpenJDK 25 HotSpot `VM_Operation::VMOp_Type` enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VMOpType {
    Halt,
    SafepointALot,
    ThreadDump,
    PrintThreads,
    FindDeadlocks,
    ClearICs,
    ForceSafepoint,
    DeoptimizeFrame,
    DeoptimizeAll,
    ZombieAll,
    Verify,
    HeapDumper,
    CollectForMetadataAllocation,
    CollectForCodeCacheAllocation,
    GC_HeapInspection,
    SerialCollectForAllocation,
    SerialGCCollect,
    ParallelCollectForAllocation,
    ParallelGCCollect,
    G1CollectForAllocation,
    G1CollectFull,
    G1PauseRemark,
    G1PauseCleanup,
    G1TryInitiateConcMark,
    ZMarkEndOld,
    ZMarkEndYoung,
    ZMarkFlushOperation,
    ZMarkStartYoung,
    ZMarkStartYoungAndOld,
    ZRelocateStartOld,
    ZRelocateStartYoung,
    ZRendezvousGCThreads,
    ZVerifyOld,
    HandshakeAllThreads,
    RedefineClasses,
    GetObjectMonitorUsage,
    GetAllStackTraces,
    GetThreadListStackTraces,
    ChangeBreakpoints,
    GetOrSetLocal,
    ChangeSingleStep,
    HeapWalkOperation,
    HeapIterateOperation,
    ReportJavaOutOfMemory,
    Exit,
    CleanClassLoaderDataMetaspaces,
    RehashStringTable,
    RehashSymbolTable,
    PrintCompileQueue,
    PrintClassHierarchy,
    PrintClasses,
    PrintMetadata,
    GTestExecuteAtSafepoint,
    RendezvousGCThreads,
}

impl VMOpType {
    pub fn name(self) -> &'static str {
        match self {
            Self::Halt => "Halt",
            Self::SafepointALot => "SafepointALot",
            Self::ThreadDump => "ThreadDump",
            Self::PrintThreads => "PrintThreads",
            Self::FindDeadlocks => "FindDeadlocks",
            Self::ClearICs => "ClearICs",
            Self::ForceSafepoint => "ForceSafepoint",
            Self::DeoptimizeFrame => "DeoptimizeFrame",
            Self::DeoptimizeAll => "DeoptimizeAll",
            Self::ZombieAll => "ZombieAll",
            Self::Verify => "Verify",
            Self::HeapDumper => "HeapDumper",
            Self::CollectForMetadataAllocation => "CollectForMetadataAllocation",
            Self::CollectForCodeCacheAllocation => "CollectForCodeCacheAllocation",
            Self::GC_HeapInspection => "GC_HeapInspection",
            Self::SerialCollectForAllocation => "SerialCollectForAllocation",
            Self::SerialGCCollect => "SerialGCCollect",
            Self::ParallelCollectForAllocation => "ParallelCollectForAllocation",
            Self::ParallelGCCollect => "ParallelGCCollect",
            Self::G1CollectForAllocation => "G1CollectForAllocation",
            Self::G1CollectFull => "G1CollectFull",
            Self::G1PauseRemark => "G1PauseRemark",
            Self::G1PauseCleanup => "G1PauseCleanup",
            Self::G1TryInitiateConcMark => "G1TryInitiateConcMark",
            Self::ZMarkEndOld => "ZMarkEndOld",
            Self::ZMarkEndYoung => "ZMarkEndYoung",
            Self::ZMarkFlushOperation => "ZMarkFlushOperation",
            Self::ZMarkStartYoung => "ZMarkStartYoung",
            Self::ZMarkStartYoungAndOld => "ZMarkStartYoungAndOld",
            Self::ZRelocateStartOld => "ZRelocateStartOld",
            Self::ZRelocateStartYoung => "ZRelocateStartYoung",
            Self::ZRendezvousGCThreads => "ZRendezvousGCThreads",
            Self::ZVerifyOld => "ZVerifyOld",
            Self::HandshakeAllThreads => "HandshakeAllThreads",
            Self::RedefineClasses => "RedefineClasses",
            Self::GetObjectMonitorUsage => "GetObjectMonitorUsage",
            Self::GetAllStackTraces => "GetAllStackTraces",
            Self::GetThreadListStackTraces => "GetThreadListStackTraces",
            Self::ChangeBreakpoints => "ChangeBreakpoints",
            Self::GetOrSetLocal => "GetOrSetLocal",
            Self::ChangeSingleStep => "ChangeSingleStep",
            Self::HeapWalkOperation => "HeapWalkOperation",
            Self::HeapIterateOperation => "HeapIterateOperation",
            Self::ReportJavaOutOfMemory => "ReportJavaOutOfMemory",
            Self::Exit => "Exit",
            Self::CleanClassLoaderDataMetaspaces => "CleanClassLoaderDataMetaspaces",
            Self::RehashStringTable => "RehashStringTable",
            Self::RehashSymbolTable => "RehashSymbolTable",
            Self::PrintCompileQueue => "PrintCompileQueue",
            Self::PrintClassHierarchy => "PrintClassHierarchy",
            Self::PrintClasses => "PrintClasses",
            Self::PrintMetadata => "PrintMetadata",
            Self::GTestExecuteAtSafepoint => "GTestExecuteAtSafepoint",
            Self::RendezvousGCThreads => "RendezvousGCThreads",
        }
    }
}

/// Core HotSpot `VM_Operation` interface executed by `VMThread`.
pub trait VM_Operation: Send {
    fn op_type(&self) -> VMOpType;

    fn name(&self) -> &'static str {
        self.op_type().name()
    }

    /// Whether this operation requires a global Stop-The-World safepoint.
    fn evaluate_at_safepoint(&self) -> bool {
        true
    }

    /// Whether nested VM operations are permitted during `doit()`.
    fn allow_nested_vm_operations(&self) -> bool {
        false
    }

    /// Runs on the calling thread before enqueueing. Returning `false` skips `doit()`.
    fn doit_prologue(&mut self) -> bool {
        true
    }

    /// Runs on the `VMThread` (at a safepoint if `evaluate_at_safepoint()` is true).
    fn doit(&mut self);

    /// Runs on the calling thread after `doit()` completes.
    fn doit_epilogue(&mut self) {}
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::share::runtime::vmThread::VMThread;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::Arc;

    struct TestVMOp {
        prologue_ran: Arc<AtomicBool>,
        doit_ran: Arc<AtomicUsize>,
        epilogue_ran: Arc<AtomicBool>,
        at_safepoint: bool,
    }

    impl VM_Operation for TestVMOp {
        fn op_type(&self) -> VMOpType {
            VMOpType::GTestExecuteAtSafepoint
        }

        fn evaluate_at_safepoint(&self) -> bool {
            self.at_safepoint
        }

        fn doit_prologue(&mut self) -> bool {
            self.prologue_ran.store(true, Ordering::Release);
            true
        }

        fn doit(&mut self) {
            self.doit_ran.fetch_add(1, Ordering::AcqRel);
        }

        fn doit_epilogue(&mut self) {
            self.epilogue_ran.store(true, Ordering::Release);
        }
    }

    #[test]
    fn test_vm_operation_lifecycle_via_vm_thread() {
        let prologue = Arc::new(AtomicBool::new(false));
        let doit = Arc::new(AtomicUsize::new(0));
        let epilogue = Arc::new(AtomicBool::new(false));

        let mut op = TestVMOp {
            prologue_ran: Arc::clone(&prologue),
            doit_ran: Arc::clone(&doit),
            epilogue_ran: Arc::clone(&epilogue),
            at_safepoint: true,
        };

        VMThread::execute(&mut op);
        assert!(prologue.load(Ordering::Acquire));
        assert_eq!(doit.load(Ordering::Acquire), 1);
        assert!(epilogue.load(Ordering::Acquire));
    }
}
