/* Port of OpenJDK 25 HotSpot jfr/writers/jfrStreamWriterHost */
#[derive(Clone, Debug, Default)]
pub struct JfrStreamWriterHost {
    pub bytes_written: usize,
}
