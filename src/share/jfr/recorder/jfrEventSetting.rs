/* Port of OpenJDK 25 HotSpot jfr/recorder/jfrEventSetting */
#[derive(Clone, Copy, Debug, Default)]
pub struct JfrEventSetting { pub threshold_ticks: i64, pub stacktrace: bool, pub enabled: bool }
