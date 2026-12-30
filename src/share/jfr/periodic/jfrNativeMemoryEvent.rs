/* Port of OpenJDK 25 HotSpot jfr/periodic/jfrNativeMemoryEvent */
#[derive(Clone, Copy, Debug, Default)]
pub struct JfrNativeMemoryEvent {
    pub mem_tag: u8,
    pub reserved: usize,
    pub committed: usize,
}
