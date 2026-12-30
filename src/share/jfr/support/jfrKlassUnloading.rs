/* Port of OpenJDK 25 HotSpot jfr/support/jfrKlassUnloading */
pub struct JfrKlassUnloading;
impl JfrKlassUnloading { pub fn on_unload(_klass_id: u64) {} }
