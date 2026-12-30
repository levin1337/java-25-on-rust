/* Port of OpenJDK 25 HotSpot gc/serial/cSpaceCounters */
#[derive(Clone, Debug, Default)]
pub struct CSpaceCounters { pub name: String, pub capacity: usize, pub used: usize }
