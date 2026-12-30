/*
 * Port of OpenJDK 25 HotSpot MemMapPrinter
 * (share/nmt/memMapPrinter.hpp / memMapPrinter.cpp)
 */

/// Formats process virtual memory mappings (`jcmd System.map`).
pub struct MemMapPrinter;

impl MemMapPrinter {
    pub fn format_mapping(from: usize, to: usize, size: usize, prot: &str, info: &str) -> String {
        format!("0x{from:016x}-0x{to:016x} {size:12} {prot:<4} {info}")
    }
}
