/* Port of OpenJDK 25 HotSpot opto/opaquenode (Opaque1/Opaque2/Opaque3/Opaque4/OpaqueZeroTripGuard) */
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpaqueNodeKind { Opaque1, Opaque2, Opaque3, Opaque4, OpaqueLoopInit, OpaqueLoopStride, OpaqueZeroTripGuard }
