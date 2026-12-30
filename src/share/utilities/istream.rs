/*
 * Port of OpenJDK 25 HotSpot inputStream
 * (share/utilities/istream.hpp / istream.cpp)
 */

/// Line-oriented input stream (`inputStream`).
pub struct InputStream<'a> {
    lines: std::str::Lines<'a>,
}

impl<'a> InputStream<'a> {
    pub fn new(input: &'a str) -> Self {
        Self {
            lines: input.lines(),
        }
    }

    pub fn next_line(&mut self) -> Option<&'a str> {
        self.lines.next()
    }
}
