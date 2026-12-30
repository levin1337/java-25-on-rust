/* Port of OpenJDK 25 HotSpot jfr/recorder/storage/jfrEpochStorage */
#[derive(Clone, Debug, Default)]
pub struct JfrEpochStorage { pub epoch_bytes: [usize; 2] }
