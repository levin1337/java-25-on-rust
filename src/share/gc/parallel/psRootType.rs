/* Port of OpenJDK 25 HotSpot gc/parallel/psRootType */
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParallelRootType { Universe, JniHandles, ObjectSynchronizer, Management, Jvmti, CodeCache, Sentinel }
