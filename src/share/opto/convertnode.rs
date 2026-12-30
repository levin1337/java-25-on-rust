/* Port of OpenJDK 25 HotSpot opto/convertnode (ConvI2L/ConvL2I/ConvI2F/ConvD2I/Round) */
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConvertNodeKind { ConvI2L, ConvL2I, ConvI2F, ConvI2D, ConvL2F, ConvL2D, ConvF2I, ConvF2L, ConvF2D, ConvD2I, ConvD2L, ConvD2F }
