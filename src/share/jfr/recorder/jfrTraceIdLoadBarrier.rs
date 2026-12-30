/* Port of OpenJDK 25 HotSpot jfr/recorder/checkpoint/types/traceid/jfrTraceIdLoadBarrier */
pub struct JfrTraceIdLoadBarrier;
impl JfrTraceIdLoadBarrier { pub fn load_barrier(id: u64) -> u64 { id } }
