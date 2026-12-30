/* Port of OpenJDK 25 HotSpot gc/parallel/parallel_globals */
pub const PARALLEL_GC_THREADS_DEFAULT: usize = 4;
pub const INITIAL_SURVIVOR_RATIO: usize = 8;
pub const MIN_SURVIVOR_RATIO: usize = 3;
pub const ADAPTIVE_SIZE_POLICY: bool = true;
