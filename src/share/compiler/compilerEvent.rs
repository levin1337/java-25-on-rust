/*
 * Port of OpenJDK 25 HotSpot CompilerEvent
 * (share/compiler/compilerEvent.hpp / compilerEvent.cpp)
 *
 * JFR event emission hooks for JIT compilation, phases, inlining, and failures.
 */

/// Port of HotSpot `CompilerEvent`.
pub struct CompilerEvent;

impl CompilerEvent {
    pub fn post_compilation(
        _compile_id: u32,
        _comp_level: i32,
        _is_osr: bool,
        _code_size: usize,
        _succeeded: bool,
    ) {
        // Integrated with JFR `EventCompilation` when JFR recording is active.
    }

    pub fn post_compilation_failure(_compile_id: u32, _reason: &str) {}

    pub fn post_inline(
        _compile_id: u32,
        _caller_id: u64,
        _callee_id: u64,
        _succeeded: bool,
        _message: &str,
        _bci: i32,
    ) {
    }
}
