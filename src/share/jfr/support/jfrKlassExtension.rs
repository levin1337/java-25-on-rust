/* Port of OpenJDK 25 HotSpot jfr/support/jfrKlassExtension */
#[derive(Clone, Copy, Debug, Default)]
pub struct JfrKlassExtension { pub trace_id: u64 }
