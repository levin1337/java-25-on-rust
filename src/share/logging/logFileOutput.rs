/*
 * Port of OpenJDK 25 HotSpot LogFileOutput
 * (share/logging/logFileOutput.hpp / logFileOutput.cpp)
 */

use super::logDecorators::LogDecorators;
use std::fs::{File, OpenOptions};
use std::io::{self, Write};

/// Rotating file output for `-Xlog:...:file=<path>:filesize=...:filecount=...` (`LogFileOutput`).
pub struct LogFileOutput {
    pub file_name: String,
    pub decorators: LogDecorators,
    pub file_count: u32,
    pub rotate_size: usize,
    pub current_size: usize,
    file: Option<File>,
}

impl LogFileOutput {
    pub const DEFAULT_FILE_COUNT: u32 = 5;
    pub const DEFAULT_ROTATE_SIZE: usize = 20 * 1024 * 1024;

    pub fn new(file_name: impl Into<String>) -> Self {
        Self {
            file_name: file_name.into(),
            decorators: LogDecorators::default(),
            file_count: Self::DEFAULT_FILE_COUNT,
            rotate_size: Self::DEFAULT_ROTATE_SIZE,
            current_size: 0,
            file: None,
        }
    }

    pub fn initialize(&mut self) -> io::Result<()> {
        let f = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.file_name)?;
        self.file = Some(f);
        Ok(())
    }

    pub fn write_line(&mut self, line: &str) -> io::Result<()> {
        if let Some(ref mut f) = self.file {
            writeln!(f, "{line}")?;
            self.current_size += line.len() + 1;
        }
        Ok(())
    }
}
