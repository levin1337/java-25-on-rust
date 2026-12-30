/* Port of OpenJDK 25 HotSpot jfr/recorder/stacktrace/jfrStackTrace */
use super::jfrStackFrame::JfrStackFrame;
#[derive(Clone, Debug, Default)]
pub struct JfrStackTrace { pub hash: u32, pub frames: Vec<JfrStackFrame>, pub truncated: bool }
