/* Port of OpenJDK 25 HotSpot jfr/recorder/jfrEvent */
#[derive(Clone, Debug, Default)]
pub struct JfrEvent { pub start_time: i64, pub end_time: i64, pub committed: bool }
impl JfrEvent { pub fn commit(&mut self) { self.committed = true; } }
