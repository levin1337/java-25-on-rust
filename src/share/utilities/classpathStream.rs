/*
 * Port of OpenJDK 25 HotSpot ClasspathStream
 * (share/utilities/classpathStream.hpp)
 */

/// Splits a platform classpath string (`;` on Windows, `:` on Unix) into entries (`ClasspathStream`).
pub struct ClasspathStream<'a> {
    parts: std::str::Split<'a, char>,
}

impl<'a> ClasspathStream<'a> {
    pub fn new(class_path: &'a str) -> Self {
        let sep = if cfg!(windows) { ';' } else { ':' };
        Self {
            parts: class_path.split(sep),
        }
    }

    pub fn next_entry(&mut self) -> Option<&'a str> {
        self.parts.next().map(|s| if s.is_empty() { "." } else { s })
    }
}
