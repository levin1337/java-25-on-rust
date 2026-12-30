/*
 * Port of OpenJDK 25 HotSpot opto/lcm (Local Code Motion)
 * (share/opto/lcm.cpp)
 */

/// Local instruction scheduling & implicit null-check folding (`PhaseCFG::schedule_local`).
pub struct LocalCodeMotion;

impl LocalCodeMotion {
    pub fn phase_name() -> &'static str {
        "LocalCodeMotion"
    }
}
