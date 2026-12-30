/*
 * Port of OpenJDK 25 HotSpot NativeEntryPoint (FFM)
 * (share/prims/nativeEntryPoint.cpp)
 */

use super::foreignGlobals::CallRegs;

/// Compiled FFM downcall entry point metadata (`NativeEntryPoint`).
#[derive(Clone, Debug)]
pub struct NativeEntryPoint {
    pub stub_address: usize,
    pub call_regs: CallRegs,
    pub needs_return_buffer: bool,
    pub captured_state_mask: i32,
    pub needs_transition: bool,
}

impl NativeEntryPoint {
    pub fn new(
        stub_address: usize,
        call_regs: CallRegs,
        needs_return_buffer: bool,
        captured_state_mask: i32,
        needs_transition: bool,
    ) -> Self {
        Self {
            stub_address,
            call_regs,
            needs_return_buffer,
            captured_state_mask,
            needs_transition,
        }
    }
}
