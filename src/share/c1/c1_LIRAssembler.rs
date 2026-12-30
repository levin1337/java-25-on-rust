/*
 * Port of OpenJDK 25 HotSpot c1_LIRAssembler
 * (share/c1/c1_LIRAssembler.hpp / c1_LIRAssembler.cpp)
 */

use super::c1_FrameMap::FrameMap;
use super::c1_MacroAssembler::C1MacroAssembler;

/// LIR-to-x86_64 code emitter (`LIR_Assembler`).
pub struct LIRAssembler {
    pub frame_map: FrameMap,
    pub masm: C1MacroAssembler,
    pub bailout_msg: Option<String>,
}

impl LIRAssembler {
    pub fn new(frame_map: FrameMap, masm: C1MacroAssembler) -> Self {
        Self {
            frame_map,
            masm,
            bailout_msg: None,
        }
    }

    pub fn bailout(&mut self, msg: impl Into<String>) {
        if self.bailout_msg.is_none() {
            self.bailout_msg = Some(msg.into());
        }
    }

    pub fn bailed_out(&self) -> bool {
        self.bailout_msg.is_some()
    }
}
