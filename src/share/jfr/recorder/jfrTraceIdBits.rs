/* Port of OpenJDK 25 HotSpot jfr/recorder/checkpoint/types/traceid/jfrTraceIdBits */
pub const TRACE_ID_META_SHIFT: u32 = 8;
pub const TRACE_ID_EPOCH_0_BIT: u64 = 1 << 0;
pub const TRACE_ID_EPOCH_1_BIT: u64 = 1 << 1;
pub const TRACE_ID_METHOD_FLAG_BIT: u64 = 1 << 2;
