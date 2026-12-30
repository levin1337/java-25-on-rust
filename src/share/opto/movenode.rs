/* Port of OpenJDK 25 HotSpot opto/movenode (CMoveI/CMoveL/CMoveP/MoveI2F/MoveF2I/ReverseBytes) */
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveNodeKind { CMoveI, CMoveL, CMoveF, CMoveD, CMoveP, MoveI2F, MoveF2I, MoveL2D, MoveD2L, ReverseBytesI, ReverseBytesL }
