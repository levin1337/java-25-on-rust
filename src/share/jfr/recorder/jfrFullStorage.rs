/* Port of OpenJDK 25 HotSpot jfr/recorder/storage/jfrFullStorage */
#[derive(Clone, Debug, Default)]
pub struct JfrFullStorage { pub buffers: Vec<Vec<u8>> }
