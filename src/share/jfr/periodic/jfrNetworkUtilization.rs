/* Port of OpenJDK 25 HotSpot jfr/periodic/jfrNetworkUtilization */
#[derive(Clone, Debug, Default)]
pub struct JfrNetworkUtilization {
    pub interface_name: String,
    pub read_rate_bps: i64,
    pub write_rate_bps: i64,
}
