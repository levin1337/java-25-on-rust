/* Port of OpenJDK 25 HotSpot jfr/support/jfrThreadExtension */
#[derive(Clone, Copy, Debug, Default)]
pub struct JfrThreadExtension { pub thread_id: u64 }
