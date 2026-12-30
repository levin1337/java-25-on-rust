/* Port of OpenJDK 25 HotSpot jfr/recorder/stacktrace/jfrStackTraceRepository */
use super::jfrStackTrace::JfrStackTrace;
use std::collections::HashMap;
#[derive(Clone, Debug, Default)]
pub struct JfrStackTraceRepository { traces: HashMap<u64, JfrStackTrace> }
impl JfrStackTraceRepository {
    pub fn add(&mut self, trace: JfrStackTrace) -> u64 {
        let id = (self.traces.len() + 1) as u64;
        self.traces.insert(id, trace);
        id
    }
    pub fn count(&self) -> usize { self.traces.len() }
}
