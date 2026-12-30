/* Port of OpenJDK 25 HotSpot jfr/support/jfrMethodData */
#[derive(Clone, Copy, Debug, Default)]
pub struct JfrMethodData { pub method_id: u64, pub flags: u16 }
