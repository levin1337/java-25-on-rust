/* Port of OpenJDK 25 HotSpot jfr/writers/jfrMemoryWriterHost */
#[derive(Clone, Debug, Default)]
pub struct JfrMemoryWriterHost {
    pub buf: Vec<u8>,
}
impl JfrMemoryWriterHost {
    pub fn write_u8(&mut self, v: u8) { self.buf.push(v); }
    pub fn write_bytes(&mut self, b: &[u8]) { self.buf.extend_from_slice(b); }
}
