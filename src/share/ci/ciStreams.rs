/*
 * Port of OpenJDK 25 HotSpot ciStreams (ciSignatureStream, ciExceptionHandlerStream)
 * (share/ci/ciStreams.hpp / ciStreams.cpp)
 */

use super::ciExceptionHandler::CiExceptionHandler;

/// Iterator over JVM method descriptor parameter types (`ciSignatureStream`).
#[derive(Clone, Debug)]
pub struct CiSignatureStream<'a> {
    sig: &'a str,
    pos: usize,
    at_return: bool,
}

impl<'a> CiSignatureStream<'a> {
    pub fn new(sig: &'a str) -> Self {
        let start = if sig.starts_with('(') { 1 } else { 0 };
        Self {
            sig,
            pos: start,
            at_return: false,
        }
    }

    pub fn is_at_return_type(&self) -> bool {
        self.at_return
    }

    pub fn next_type(&mut self) -> Option<&'a str> {
        let bytes = self.sig.as_bytes();
        if self.pos >= bytes.len() {
            return None;
        }
        if bytes[self.pos] == b')' {
            self.pos += 1;
            self.at_return = true;
        }
        if self.pos >= bytes.len() {
            return None;
        }
        let start = self.pos;
        while self.pos < bytes.len() && bytes[self.pos] == b'[' {
            self.pos += 1;
        }
        if self.pos < bytes.len() && bytes[self.pos] == b'L' {
            while self.pos < bytes.len() && bytes[self.pos] != b';' {
                self.pos += 1;
            }
            if self.pos < bytes.len() {
                self.pos += 1;
            }
        } else if self.pos < bytes.len() {
            self.pos += 1;
        }
        Some(&self.sig[start..self.pos])
    }
}

/// Iterator over exception handlers covering a specific BCI (`ciExceptionHandlerStream`).
pub struct CiExceptionHandlerStream<'a> {
    handlers: &'a [CiExceptionHandler],
    bci: i32,
    pos: usize,
}

impl<'a> CiExceptionHandlerStream<'a> {
    pub fn new(handlers: &'a [CiExceptionHandler], bci: i32) -> Self {
        Self {
            handlers,
            bci,
            pos: 0,
        }
    }

    pub fn next_handler(&mut self) -> Option<&'a CiExceptionHandler> {
        while self.pos < self.handlers.len() {
            let h = &self.handlers[self.pos];
            self.pos += 1;
            if self.bci < 0 || h.covers(self.bci) {
                return Some(h);
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ci_signature_stream_parses_params_and_return() {
        let mut s = CiSignatureStream::new("(I[Ljava/lang/String;J)Z");
        assert_eq!(s.next_type(), Some("I"));
        assert!(!s.is_at_return_type());
        assert_eq!(s.next_type(), Some("[Ljava/lang/String;"));
        assert_eq!(s.next_type(), Some("J"));
        assert_eq!(s.next_type(), Some("Z"));
        assert!(s.is_at_return_type());
        assert_eq!(s.next_type(), None);
    }
}
