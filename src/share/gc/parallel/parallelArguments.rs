/* Port of OpenJDK 25 HotSpot gc/parallel/parallelArguments */
#[derive(Clone, Debug, Default)]
pub struct ParallelArguments { pub parallel_gc_threads: usize, pub initial_heap_size: usize, pub max_heap_size: usize }
