/* Port of OpenJDK 25 HotSpot opto/arraycopynode (ArrayCopyNode) */
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArrayCopyKind { None, ArrayCopy, CloneBasic, CloneOop, CopyOf, CopyOfRange }
