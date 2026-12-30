/* Port of OpenJDK 25 HotSpot opto/mulnode (Mul/And/Shift/FMA) */
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MulNodeKind { MulI, MulL, MulF, MulD, MulHiL, AndI, AndL, LShiftI, RShiftI, URShiftI, LShiftL, RShiftL, URShiftL, FmaD, FmaF }
