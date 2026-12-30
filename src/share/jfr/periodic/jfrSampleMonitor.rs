/* Port of OpenJDK 25 HotSpot jfr/periodic/jfrSampleMonitor */
#[derive(Clone, Debug, Default)]
pub struct JfrSampleMonitor {
    pub active: bool,
}
