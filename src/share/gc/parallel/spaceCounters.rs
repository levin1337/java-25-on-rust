/* Port of OpenJDK 25 HotSpot gc/parallel/spaceCounters */
#[derive(Clone, Debug, Default)]
pub struct SpaceCounters { pub name: String, pub max_capacity: usize, pub current_capacity: usize, pub used: usize }
