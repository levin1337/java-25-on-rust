/*
 * Port of OpenJDK 25 HotSpot opto/adlcVMDeps
 * (share/opto/adlcVMDeps.hpp)
 */

/// C2/ADLC shared constants (`AdlcVMDeps`).
pub struct AdlcVMDeps;

impl AdlcVMDeps {
    pub const NONE: i32 = 0;
    pub const USE: i32 = 1;
    pub const DEF: i32 = 2;
    pub const KILL: i32 = 4;
    pub const TEMP: i32 = 8;
}
