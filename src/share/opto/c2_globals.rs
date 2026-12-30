/*
 * Port of OpenJDK 25 HotSpot opto/c2_globals
 * (share/opto/c2_globals.hpp)
 */

pub const DO_ESCAPE_ANALYSIS: bool = true;
pub const ELIMINATE_ALLOCATIONS: bool = true;
pub const ELIMINATE_LOCKS: bool = true;
pub const USE_SUPERWORD: bool = true;
pub const USE_LOOP_PREDICATE: bool = true;
pub const LOOP_UNROLL_LIMIT: i32 = 60;
pub const MAX_NODE_LIMIT: i32 = 80_000;
pub const LIVE_NODE_COUNT_INLINING_CUTOFF: i32 = 40_000;
pub const OPTIMIZE_STRING_CONCAT: bool = true;
