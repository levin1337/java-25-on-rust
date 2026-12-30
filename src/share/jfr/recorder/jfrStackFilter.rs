/* Port of OpenJDK 25 HotSpot jfr/recorder/stacktrace/jfrStackFilter */
#[derive(Clone, Debug, Default)]
pub struct JfrStackFilter { pub excluded_classes: Vec<String>, pub excluded_methods: Vec<String> }
