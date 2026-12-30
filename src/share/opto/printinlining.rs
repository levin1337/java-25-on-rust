/* Port of OpenJDK 25 HotSpot opto/printinlining (share/opto/printinlining.cpp) */
/// Formatter for `-XX:+PrintInlining` output.
pub struct PrintInlining;
impl PrintInlining {
    pub fn format_entry(bci: i32, level: i32, method: &str, bytes: usize, msg: &str) -> String {
        let indent = "  ".repeat(level.max(0) as usize);
        format!("{indent}@{bci}  {method} ({bytes} bytes)  {msg}")
    }
}
