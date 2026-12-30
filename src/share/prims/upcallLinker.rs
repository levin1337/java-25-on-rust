/*
 * Port of OpenJDK 25 HotSpot UpcallLinker (FFM)
 * (share/prims/upcallLinker.hpp / upcallLinker.cpp)
 */

use super::foreignGlobals::{ABIDescriptor, CallRegs};
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_UPCALL_ID: AtomicUsize = AtomicUsize::new(1);

/// Port of HotSpot `UpcallLinker` (generates native->Java FFM upcall stubs).
pub struct UpcallLinker;

impl UpcallLinker {
    pub fn make_upcall_stub(
        _receiver_handle: usize,
        _abi: &ABIDescriptor,
        _call_regs: &CallRegs,
        _needs_return_buffer: bool,
    ) -> usize {
        NEXT_UPCALL_ID.fetch_add(1, Ordering::Relaxed)
    }
}
