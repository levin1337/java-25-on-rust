/*
 * Port of OpenJDK 25 HotSpot LogFileStreamOutput
 * (share/logging/logFileStreamOutput.hpp / logFileStreamOutput.cpp)
 */

use super::logDecorators::LogDecorators;
use std::io::{self, Write};

/// Base stream output for stdout/stderr/file `-Xlog` targets (`LogFileStreamOutput`).
pub struct LogFileStreamOutput {
    pub name: String,
    pub decorators: LogDecorators,
    pub is_stdout: bool,
    pub is_stderr: bool,
}

impl LogFileStreamOutput {
    pub fn stdout() -> Self {
        Self {
            name: "stdout".into(),
            decorators: LogDecorators::default(),
            is_stdout: true,
            is_stderr: false,
        }
    }

    pub fn stderr() -> Self {
        Self {
            name: "stderr".into(),
            decorators: LogDecorators::default(),
            is_stdout: false,
            is_stderr: true,
        }
    }

    pub fn write_line(&self, line: &str) -> io::Result<()> {
        if self.is_stderr {
            let mut err = io::stderr().lock();
            writeln!(err, "{line}")
        } else {
            let mut out = io::stdout().lock();
            writeln!(out, "{line}")
        }
    }
}
