/* Port of OpenJDK 25 HotSpot gc/parallel/psVirtualspace */
#[derive(Clone, Debug, Default)]
pub struct PSVirtualSpace { pub reserved_size: usize, pub committed_size: usize, pub alignment: usize }
