/*
 * Port of OpenJDK 25 HotSpot CompilationFailureInfo
 * (share/compiler/compilationFailureInfo.hpp / compilationFailureInfo.cpp)
 */

/// Diagnostics captured when a JIT compilation bails out or crashes (`CompilationFailureInfo`).
#[derive(Clone, Debug, Default)]
pub struct CompilationFailureInfo {
    pub compile_id: u32,
    pub method_name: String,
    pub failure_reason: String,
    pub bci: i32,
}

impl CompilationFailureInfo {
    pub fn new(compile_id: u32, method_name: impl Into<String>, failure_reason: impl Into<String>, bci: i32) -> Self {
        Self {
            compile_id,
            method_name: method_name.into(),
            failure_reason: failure_reason.into(),
            bci,
        }
    }
}
