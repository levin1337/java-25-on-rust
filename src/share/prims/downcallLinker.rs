/*
 * Port of OpenJDK 25 HotSpot DowncallLinker (FFM)
 * (share/prims/downcallLinker.hpp / downcallLinker.cpp)
 */

use super::foreignGlobals::{ABIDescriptor, CallRegs};
use super::nativeEntryPoint::NativeEntryPoint;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_DOWNCALL_ID: AtomicUsize = AtomicUsize::new(1);

/// Port of HotSpot `DowncallLinker` (generates FFM downcall stubs).
pub struct DowncallLinker;

impl DowncallLinker {
    pub fn make_downcall_stub(
        _abi: &ABIDescriptor,
        call_regs: CallRegs,
        needs_return_buffer: bool,
        captured_state_mask: i32,
        needs_transition: bool,
    ) -> NativeEntryPoint {
        let id = NEXT_DOWNCALL_ID.fetch_add(1, Ordering::Relaxed);
        NativeEntryPoint::new(
            id,
            call_regs,
            needs_return_buffer,
            captured_state_mask,
            needs_transition,
        )
    }
}
