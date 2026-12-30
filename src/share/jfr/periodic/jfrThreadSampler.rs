/* Port of OpenJDK 25 HotSpot jfr/periodic/jfrThreadSampler */
#[derive(Clone, Debug, Default)]
pub struct JfrThreadSampler {
    pub interval_java_ms: u64,
    pub interval_native_ms: u64,
    pub running: bool,
}
