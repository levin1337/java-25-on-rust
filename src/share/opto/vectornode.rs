/* Port of OpenJDK 25 HotSpot opto/vectornode (VectorNode / LoadVector / StoreVector / AddV / MulV) */
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VectorNodeKind { LoadVector, StoreVector, ReplicateB, ReplicateI, ReplicateL, AddVB, AddVI, AddVL, AddVF, AddVD, MulVI, MulVL, MulVF, MulVD, AndV, OrV, XorV }
