/*
 * Port of OpenJDK 25 HotSpot CompilationLog
 * (share/compiler/compilationLog.hpp / compilationLog.cpp)
 *
 * Ring-buffer event log of recent JIT compilations for hs_err crash reports.
 */

use std::collections::VecDeque;

#[derive(Clone, Debug)]
pub struct CompilationLogEntry {
    pub compile_id: u32,
    pub comp_level: i32,
    pub is_osr: bool,
    pub method_name: String,
    pub message: String,
}

/// Port of HotSpot `CompilationLog`.
#[derive(Clone, Debug)]
pub struct CompilationLog {
    entries: VecDeque<CompilationLogEntry>,
    capacity: usize,
}

impl CompilationLog {
    pub fn new(capacity: usize) -> Self {
        Self {
            entries: VecDeque::with_capacity(capacity),
            capacity: capacity.max(1),
        }
    }

    pub fn log_compile(&mut self, compile_id: u32, comp_level: i32, is_osr: bool, method_name: &str) {
        self.push(CompilationLogEntry {
            compile_id,
            comp_level,
            is_osr,
            method_name: method_name.to_string(),
            message: "compile".to_string(),
        });
    }

    pub fn log_failure(&mut self, compile_id: u32, comp_level: i32, method_name: &str, reason: &str) {
        self.push(CompilationLogEntry {
            compile_id,
            comp_level,
            is_osr: false,
            method_name: method_name.to_string(),
            message: format!("COMPILE SKIPPED: {reason}"),
        });
    }

    fn push(&mut self, entry: CompilationLogEntry) {
        if self.entries.len() == self.capacity {
            self.entries.pop_front();
        }
        self.entries.push_back(entry);
    }

    pub fn entries(&self) -> &VecDeque<CompilationLogEntry> {
        &self.entries
    }
}
