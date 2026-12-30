/* Port of OpenJDK 25 HotSpot jfr/recorder/stacktrace/jfrStackFrame */
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct JfrStackFrame { pub method_id: u64, pub bci: i32, pub line_number: i32, pub frame_type: u8 }
