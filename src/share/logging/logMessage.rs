/*
 * Port of OpenJDK 25 HotSpot LogMessage
 * (share/logging/logMessage.hpp)
 */

use super::logMessageBuffer::LogMessageBuffer;

/// RAII multi-line log message flushed as a single atomic unit (`LogMessageImpl`).
#[derive(Clone, Debug, Default)]
pub struct LogMessage {
    buffer: LogMessageBuffer,
    tag_name: String,
}

impl LogMessage {
    pub fn new(tag_name: impl Into<String>) -> Self {
        Self {
            buffer: LogMessageBuffer::new(),
            tag_name: tag_name.into(),
        }
    }

    pub fn info(&mut self, msg: impl Into<String>) {
        self.buffer.write(3, msg);
    }

    pub fn debug(&mut self, msg: impl Into<String>) {
        self.buffer.write(2, msg);
    }

    pub fn flush(&mut self) -> Vec<String> {
        let out = self
            .buffer
            .lines()
            .iter()
            .map(|(_, s)| format!("[{}] {s}", self.tag_name))
            .collect();
        self.buffer.reset();
        out
    }
}
