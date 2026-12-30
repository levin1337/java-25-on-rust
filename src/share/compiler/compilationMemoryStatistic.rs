/*
 * Port of OpenJDK 25 HotSpot CompilationMemoryStatistic
 * (share/compiler/compilationMemoryStatistic.hpp / compilationMemoryStatistic.cpp)
 */

use super::compilationMemStatInternals::ArenaStatCounter;
use std::sync::{Mutex, OnceLock};

/// Recorded peak memory footprint for a single JIT compilation (`MemStatStore` entry).
#[derive(Clone, Debug)]
pub struct CompilationMemStatRecord {
    pub method_name: String,
    pub compiler_type: String,
    pub peak_bytes: usize,
    pub result_ok: bool,
}

static MEM_STAT_RECORDS: OnceLock<Mutex<Vec<CompilationMemStatRecord>>> = OnceLock::new();

fn records() -> &'static Mutex<Vec<CompilationMemStatRecord>> {
    MEM_STAT_RECORDS.get_or_init(|| Mutex::new(Vec::new()))
}

/// Port of HotSpot `CompilationMemoryStatistic`.
pub struct CompilationMemoryStatistic;

impl CompilationMemoryStatistic {
    pub fn on_end_compilation(method_name: &str, compiler_type: &str, counter: &ArenaStatCounter, result_ok: bool) {
        records().lock().unwrap().push(CompilationMemStatRecord {
            method_name: method_name.to_string(),
            compiler_type: compiler_type.to_string(),
            peak_bytes: counter.peak(),
            result_ok,
        });
    }

    pub fn snapshot() -> Vec<CompilationMemStatRecord> {
        records().lock().unwrap().clone()
    }
}
