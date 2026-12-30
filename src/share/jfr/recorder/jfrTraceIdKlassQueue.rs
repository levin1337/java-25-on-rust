/* Port of OpenJDK 25 HotSpot jfr/recorder/checkpoint/types/traceid/jfrTraceIdKlassQueue */
#[derive(Clone, Debug, Default)]
pub struct JfrTraceIdKlassQueue { pub klasses: Vec<usize> }
