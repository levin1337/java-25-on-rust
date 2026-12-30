/* Port of OpenJDK 25 HotSpot jfr/recorder/checkpoint/types/traceid/jfrTraceIdEpoch */
use std::sync::atomic::{AtomicBool, AtomicU16, Ordering};
static EPOCH_STATE: AtomicBool = AtomicBool::new(false);
static EPOCH_GEN: AtomicU16 = AtomicU16::new(1);
pub struct JfrTraceIdEpoch;
impl JfrTraceIdEpoch {
    pub fn epoch() -> bool { EPOCH_STATE.load(Ordering::Acquire) }
    pub fn epoch_generation() -> u16 { EPOCH_GEN.load(Ordering::Acquire) }
    pub fn shift_epoch() {
        EPOCH_STATE.fetch_xor(true, Ordering::AcqRel);
        EPOCH_GEN.fetch_add(1, Ordering::AcqRel);
    }
}
