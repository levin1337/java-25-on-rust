/* Port of OpenJDK 25 HotSpot jfr/recorder/storage/jfrReferenceCountedStorage */
#[derive(Clone, Debug, Default)]
pub struct JfrReferenceCountedStorage { pub ref_count: usize }
