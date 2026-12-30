/*
 * Port of OpenJDK 25 HotSpot CodeHeapState
 * (share/code/codeHeapState.hpp / codeHeapState.cpp)
 */

/// Diagnostic analytics for CodeHeap utilization (`jcmd Compiler.CodeHeap_Analytics`).
#[derive(Clone, Debug, Default)]
pub struct CodeHeapState {
    pub heap_name: String,
    pub total_size: usize,
    pub used_size: usize,
    pub free_size: usize,
    pub nmethod_count: usize,
    pub adapter_count: usize,
    pub stub_count: usize,
}

impl CodeHeapState {
    pub fn new(heap_name: impl Into<String>, total_size: usize) -> Self {
        Self {
            heap_name: heap_name.into(),
            total_size,
            used_size: 0,
            free_size: total_size,
            nmethod_count: 0,
            adapter_count: 0,
            stub_count: 0,
        }
    }

    pub fn format_summary(&self) -> String {
        format!(
            "CodeHeap '{}': size={}Kb used={}Kb free={}Kb nmethods={} adapters={} stubs={}",
            self.heap_name,
            self.total_size / 1024,
            self.used_size / 1024,
            self.free_size / 1024,
            self.nmethod_count,
            self.adapter_count,
            self.stub_count,
        )
    }
}
