/*
 * Port of OpenJDK 25 HotSpot utilities/forbiddenFunctions
 * (share/utilities/forbiddenFunctions.hpp)
 */

pub const FORBIDDEN_LIBC_FUNCTIONS: &[&str] = &[
    "malloc", "calloc", "realloc", "free", "strdup", "exit", "_exit", "sprintf",
];
