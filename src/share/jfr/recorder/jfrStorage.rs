/* Port of OpenJDK 25 HotSpot jfr/recorder/storage/jfrStorage */
#[derive(Clone, Debug, Default)]
pub struct JfrStorage { pub global_buffer_count: usize, pub thread_buffer_size: usize }
