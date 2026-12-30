/* Port of OpenJDK 25 HotSpot gc/serial/serialArguments */
#[derive(Clone, Debug, Default)]
pub struct SerialArguments { pub initial_heap_size: usize, pub max_heap_size: usize }
