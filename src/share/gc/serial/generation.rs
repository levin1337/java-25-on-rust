/* Port of OpenJDK 25 HotSpot gc/serial/generation */
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GenerationName { DefNew, MarkSweepCompact }
#[derive(Clone, Debug)]
pub struct GenerationSpec { pub name: GenerationName, pub init_size: usize, pub max_size: usize }
