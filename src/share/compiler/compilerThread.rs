/*
 * Port of OpenJDK 25 HotSpot CompilerThread
 * (share/compiler/compilerThread.hpp / compilerThread.cpp)
 */

use super::compilationMemStatInternals::ArenaStatCounter;

/// Per-compiler-thread state (`CompilerThread`).
#[derive(Clone, Debug)]
pub struct CompilerThread {
    pub name: String,
    pub thread_id: u64,
    pub compiler_name: String,
    pub current_task_id: Option<u32>,
    pub mem_stat: ArenaStatCounter,
    pub can_call_java: bool,
}

impl CompilerThread {
    pub fn new(name: impl Into<String>, thread_id: u64, compiler_name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            thread_id,
            compiler_name: compiler_name.into(),
            current_task_id: None,
            mem_stat: ArenaStatCounter::new(),
            can_call_java: false,
        }
    }

    pub fn is_compiler_thread(&self) -> bool {
        true
    }

    pub fn is_hidden_from_external_view(&self) -> bool {
        true
    }
}
