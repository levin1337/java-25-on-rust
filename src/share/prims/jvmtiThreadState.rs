/*
 * Port of OpenJDK 25 HotSpot JvmtiThreadState
 * (share/prims/jvmtiThreadState.hpp / jvmtiThreadState.cpp)
 */

/// Per-JavaThread JVMTI state (`JvmtiThreadState`).
#[derive(Clone, Debug, Default)]
pub struct JvmtiThreadState {
    pub thread_id: u64,
    pub is_interp_only_mode: bool,
    pub cur_stack_depth: i32,
    pub earlyret_state: i32,
    pub hide_single_stepping: bool,
}

impl JvmtiThreadState {
    pub fn new(thread_id: u64) -> Self {
        Self {
            thread_id,
            is_interp_only_mode: false,
            cur_stack_depth: -1,
            earlyret_state: 0,
            hide_single_stepping: false,
        }
    }

    pub fn enter_interp_only_mode(&mut self) {
        self.is_interp_only_mode = true;
    }

    pub fn leave_interp_only_mode(&mut self) {
        self.is_interp_only_mode = false;
    }
}
