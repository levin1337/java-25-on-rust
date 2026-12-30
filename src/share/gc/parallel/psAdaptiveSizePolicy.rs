/* Port of OpenJDK 25 HotSpot gc/parallel/psAdaptiveSizePolicy */
#[derive(Clone, Debug, Default)]
pub struct PSAdaptiveSizePolicy { pub eden_size: usize, pub survivor_size: usize, pub tenuring_threshold: u32 }
