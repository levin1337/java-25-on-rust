/*
 * Port of OpenJDK 25 HotSpot ClassPrinter
 * (share/classfile/classPrinter.hpp / classPrinter.cpp)
 */

/// Diagnostic class/method/bytecode printer (`jcmd VM.classes` / `ClassPrinter`).
pub struct ClassPrinter;

impl ClassPrinter {
    pub const PRINT_METHOD_NAME: u32 = 1 << 0;
    pub const PRINT_BYTECODE: u32 = 1 << 1;
    pub const PRINT_BYTECODE_ADDR: u32 = 1 << 2;
    pub const PRINT_DYNAMIC: u32 = 1 << 3;
    pub const PRINT_METHOD_HANDLE: u32 = 1 << 4;
    pub const PRINT_CLASS_DETAILS: u32 = 1 << 5;

    pub fn format_class_header(name: &str, super_name: Option<&str>, flags: u16) -> String {
        format!(
            "class {name} extends {} (flags=0x{flags:04x})",
            super_name.unwrap_or("<none>")
        )
    }
}
