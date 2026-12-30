/* Port of OpenJDK 25 HotSpot jfr/support/jfrFilter */
#[derive(Clone, Debug, Default)]
pub struct JfrFilter { pub patterns: Vec<String> }
