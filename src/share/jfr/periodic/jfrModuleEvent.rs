/* Port of OpenJDK 25 HotSpot jfr/periodic/jfrModuleEvent */
#[derive(Clone, Debug)]
pub struct JfrModuleEvent {
    pub module_name: String,
    pub version: Option<String>,
}
