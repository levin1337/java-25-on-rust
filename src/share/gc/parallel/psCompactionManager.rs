/* Port of OpenJDK 25 HotSpot gc/parallel/psCompactionManager */
#[derive(Clone, Debug, Default)]
pub struct ParCompactionManager { pub marking_stack: Vec<usize>, pub region_stack: Vec<usize> }
