/*
 * Port of OpenJDK 25 HotSpot NativeCallStackPrinter
 * (share/nmt/nativeCallStackPrinter.hpp / nativeCallStackPrinter.cpp)
 */

/// Formats cached native call stacks for NMT detail reports (`NativeCallStackPrinter`).
pub struct NativeCallStackPrinter;

impl NativeCallStackPrinter {
    pub fn format_frames(frames: &[usize]) -> String {
        let mut out = String::new();
        for &pc in frames {
            out.push_str(&format!("  [0x{pc:016x}]\n"));
        }
        out
    }
}
