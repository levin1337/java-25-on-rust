/*
 * Port of OpenJDK 25 HotSpot utilities/debug
 * (share/utilities/debug.hpp / debug.cpp)
 */

/// HotSpot fatal/guarantee/unimplemented assertion helpers.
pub fn report_vm_error(file: &str, line: u32, error_msg: &str, detail_msg: &str) -> ! {
    panic!("VM Error at {file}:{line}: {error_msg} ({detail_msg})");
}

pub fn report_should_not_reach_here(file: &str, line: u32) -> ! {
    panic!("ShouldNotReachHere() at {file}:{line}");
}

pub fn report_unimplemented(file: &str, line: u32) -> ! {
    panic!("Unimplemented() at {file}:{line}");
}
