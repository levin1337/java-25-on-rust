/* Port of OpenJDK 25 HotSpot jfr/recorder/storage/jfrMemorySpace */
#[derive(Clone, Debug, Default)]
pub struct JfrMemorySpace { pub min_elem_size: usize, pub limit_size: usize }
