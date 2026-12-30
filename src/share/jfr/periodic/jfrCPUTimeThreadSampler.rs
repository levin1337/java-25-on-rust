/* Port of OpenJDK 25 HotSpot jfr/periodic/jfrCPUTimeThreadSampler */
#[derive(Clone, Debug, Default)]
pub struct JfrCPUTimeThreadSampler {
    pub enabled: bool,
    pub throttle_rate_hz: f64,
}
