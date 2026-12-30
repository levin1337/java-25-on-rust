/* Port of OpenJDK 25 HotSpot jfr/recorder/storage/jfrStorageControl */
#[derive(Clone, Debug, Default)]
pub struct JfrStorageControl { pub full_count: usize, pub global_count_total: usize }
