/* Port of OpenJDK 25 HotSpot gc/parallel/psCardTable */
#[derive(Clone, Debug, Default)]
pub struct PSCardTable { pub cards: Vec<u8> }
