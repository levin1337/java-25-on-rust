/*
 * Port of OpenJDK 25 HotSpot JvmtiAgentThread
 * (share/prims/jvmtiAgentThread.hpp / jvmtiAgentThread.cpp)
 */

/// Metadata for a JVMTI agent-spawned thread (`JvmtiAgentThread`).
#[derive(Clone, Debug)]
pub struct JvmtiAgentThread {
    pub name: String,
    pub start_fn: usize,
    pub start_arg: usize,
}

impl JvmtiAgentThread {
    pub fn new(name: impl Into<String>, start_fn: usize, start_arg: usize) -> Self {
        Self {
            name: name.into(),
            start_fn,
            start_arg,
        }
    }
}
