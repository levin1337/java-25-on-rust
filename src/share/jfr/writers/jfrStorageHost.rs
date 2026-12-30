/* Port of OpenJDK 25 HotSpot jfr/writers/jfrStorageHost */
#[derive(Clone, Debug, Default)]
pub struct JfrStorageHost {
    pub flushed_bytes: usize,
}
