/* Port of OpenJDK 25 HotSpot jfr/periodic/jfrCompilerQueueUtilization */
#[derive(Clone, Debug, Default)]
pub struct JfrCompilerQueueUtilization {
    pub compiler_name: String,
    pub added_rate: f64,
    pub removed_rate: f64,
    pub queue_size: i64,
}
