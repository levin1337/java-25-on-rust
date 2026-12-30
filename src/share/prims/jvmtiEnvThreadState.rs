/*
 * Port of OpenJDK 25 HotSpot JvmtiEnvThreadState
 * (share/prims/jvmtiEnvThreadState.hpp / jvmtiEnvThreadState.cpp)
 */

/// Per-(JvmtiEnv, JavaThread) event & frame-pop tracking (`JvmtiEnvThreadState`).
#[derive(Clone, Debug, Default)]
pub struct JvmtiEnvThreadState {
    pub thread_id: u64,
    pub frame_pops: Vec<usize>,
    pub event_enable_mask: u64,
}

impl JvmtiEnvThreadState {
    pub fn new(thread_id: u64) -> Self {
        Self {
            thread_id,
            frame_pops: Vec::new(),
            event_enable_mask: 0,
        }
    }

    pub fn set_frame_pop(&mut self, frame_number: usize) {
        if !self.frame_pops.contains(&frame_number) {
            self.frame_pops.push(frame_number);
        }
    }

    pub fn clear_frame_pop(&mut self, frame_number: usize) {
        self.frame_pops.retain(|&f| f != frame_number);
    }
}
