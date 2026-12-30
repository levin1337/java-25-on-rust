/*
 * Port of OpenJDK 25 HotSpot NativeStackPrinter
 * (share/utilities/nativeStackPrinter.hpp / nativeStackPrinter.cpp)
 */

/// Formats native C/Rust stack frames for crash dumps (`NativeStackPrinter`).
pub struct NativeStackPrinter;

impl NativeStackPrinter {
    pub fn print_stack_frames(pcs: &[usize]) -> String {
        let mut out = String::from("Native frames:\n");
        for &pc in pcs {
            out.push_str(&format!("C  [0x{pc:016x}]\n"));
        }
        out
    }
}
