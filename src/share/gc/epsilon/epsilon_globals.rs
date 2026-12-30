/* Port of OpenJDK 25 HotSpot gc/epsilon/epsilon_globals */
pub const EPSILON_PRINT_HEAP_STEPS: usize = 20;
pub const EPSILON_UPDATE_COUNTERS_STEP: usize = 1024 * 1024;
pub const EPSILON_MAX_TLAB_SIZE: usize = 4 * 1024 * 1024;
pub const EPSILON_ELASTIC_TLAB: bool = true;
pub const EPSILON_ELASTIC_TLAB_DECAY: bool = true;
