/*
 * Port of OpenJDK 25 HotSpot JvmtiDeferredUpdates
 * (share/prims/jvmtiDeferredUpdates.hpp / jvmtiDeferredUpdates.cpp)
 */

use crate::share::runtime::vframe_hp::JvmtiDeferredLocalVariableSet;

/// Per-thread deferred JVMTI updates applied upon deoptimization (`JvmtiDeferredUpdates`).
#[derive(Clone, Debug, Default)]
pub struct JvmtiDeferredUpdates {
    pub relock_count_after_wait: i32,
    pub deferred_locals: Vec<JvmtiDeferredLocalVariableSet>,
}

impl JvmtiDeferredUpdates {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn inc_relock_count_after_wait(&mut self) {
        self.relock_count_after_wait += 1;
    }

    pub fn get_and_reset_relock_count_after_wait(&mut self) -> i32 {
        let c = self.relock_count_after_wait;
        self.relock_count_after_wait = 0;
        c
    }
}
