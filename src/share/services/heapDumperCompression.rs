/*
 * Port of OpenJDK 25 HotSpot HeapDumperCompression
 * (share/services/heapDumperCompression.hpp / heapDumperCompression.cpp)
 *
 * Gzip-compressed HPROF dump writer backed by flate2.
 */

use flate2::write::GzEncoder;
use flate2::Compression;
use std::io::{self, Write};

/// Backend writer abstraction (`AbstractWriter`).
pub trait AbstractWriter {
    fn write_bytes(&mut self, data: &[u8]) -> io::Result<()>;
    fn flush_writer(&mut self) -> io::Result<()>;
}

/// Uncompressed writer (`FileWriter` / memory buffer).
pub struct VecWriter {
    buf: Vec<u8>,
}

impl VecWriter {
    pub fn new() -> Self {
        Self { buf: Vec::new() }
    }

    pub fn into_inner(self) -> Vec<u8> {
        self.buf
    }
}

impl Default for VecWriter {
    fn default() -> Self {
        Self::new()
    }
}

impl AbstractWriter for VecWriter {
    fn write_bytes(&mut self, data: &[u8]) -> io::Result<()> {
        self.buf.extend_from_slice(data);
        Ok(())
    }

    fn flush_writer(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Gzip compressor (`GZipCompressor`) matching HotSpot's level 1..=9 HPROF compression.
pub struct GZipCompressor {
    level: u32,
}

impl GZipCompressor {
    pub fn new(level: u32) -> Self {
        Self {
            level: level.clamp(1, 9),
        }
    }

    pub fn level(&self) -> u32 {
        self.level
    }

    pub fn compress(&self, input: &[u8]) -> io::Result<Vec<u8>> {
        let mut encoder = GzEncoder::new(Vec::new(), Compression::new(self.level));
        encoder.write_all(input)?;
        encoder.finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::read::GzDecoder;
    use std::io::Read;

    #[test]
    fn gzip_compressor_roundtrip() {
        let comp = GZipCompressor::new(6);
        let payload = b"JAVA PROFILE 1.0.2\0heap dump test payload";
        let gz = comp.compress(payload).unwrap();
        let mut dec = GzDecoder::new(&gz[..]);
        let mut out = Vec::new();
        dec.read_to_end(&mut out).unwrap();
        assert_eq!(out, payload);
    }
}
