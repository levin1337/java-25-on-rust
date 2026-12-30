/* Port of OpenJDK 25 HotSpot opto/countbitsnode (CountLeadingZeros/CountTrailingZeros/PopCount) */
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CountBitsNodeKind { CountLeadingZerosI, CountLeadingZerosL, CountTrailingZerosI, CountTrailingZerosL, PopCountI, PopCountL }
