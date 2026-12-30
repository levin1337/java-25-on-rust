/*
 * Port of OpenJDK 25 HotSpot LogMessageBuffer
 * (share/logging/logMessageBuffer.hpp / logMessageBuffer.cpp)
 */

/// Multi-line atomic log message buffer (`LogMessageBuffer`).
#[derive(Clone, Debug, Default)]
pub struct LogMessageBuffer {
    lines: Vec<(u8, String)>,
}

impl LogMessageBuffer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn write(&mut self, level: u8, msg: impl Into<String>) {
        self.lines.push((level, msg.into()));
    }

    pub fn lines(&self) -> &[(u8, String)] {
        &self.lines
    }

    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    pub fn reset(&mut self) {
        self.lines.clear();
    }
}
