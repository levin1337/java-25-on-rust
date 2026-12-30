/*
 * Port of OpenJDK 25 HotSpot compiler_globals
 * (share/compiler/compiler_globals.hpp)
 */

pub const TIERED_COMPILATION_DEFAULT: bool = true;
pub const BACKGROUND_COMPILATION_DEFAULT: bool = true;
pub const COMPILE_THRESHOLD_DEFAULT: i32 = 10_000;
pub const TIER3_INVOCATION_THRESHOLD_DEFAULT: i32 = 200;
pub const TIER4_INVOCATION_THRESHOLD_DEFAULT: i32 = 5_000;
pub const TIER3_BACKEDGE_THRESHOLD_DEFAULT: i32 = 60_000;
pub const TIER4_BACKEDGE_THRESHOLD_DEFAULT: i32 = 40_000;
pub const MAX_INLINE_SIZE_DEFAULT: i32 = 35;
pub const FREQ_INLINE_SIZE_DEFAULT: i32 = 325;
pub const MAX_INLINE_LEVEL_DEFAULT: i32 = 15;
pub const USE_ON_STACK_REPLACEMENT_DEFAULT: bool = true;
