/* Port of OpenJDK 25 HotSpot jfr/recorder/storage/jfrVirtualMemory */
#[derive(Clone, Debug, Default)]
pub struct JfrVirtualMemory { pub reserved_size: usize, pub committed_size: usize }
