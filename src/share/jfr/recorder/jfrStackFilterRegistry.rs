/* Port of OpenJDK 25 HotSpot jfr/recorder/stacktrace/jfrStackFilterRegistry */
use super::jfrStackFilter::JfrStackFilter;
#[derive(Clone, Debug, Default)]
pub struct JfrStackFilterRegistry { pub filters: Vec<(i64, JfrStackFilter)> }
