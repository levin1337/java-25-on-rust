/*
 * Port of OpenJDK 25 HotSpot opto/gcm (Global Code Motion)
 * (share/opto/gcm.cpp)
 */

/// Global Code Motion (schedule_early + schedule_late + hoist/sink) (`PhaseCFG::global_code_motion`).
pub struct GlobalCodeMotion;

impl GlobalCodeMotion {
    pub fn phase_name() -> &'static str {
        "GlobalCodeMotion"
    }
}
