/* Port of OpenJDK 25 HotSpot opto/intrinsicnode (StrIndexOf/StrComp/StrEquals/EncodeISOArray) */
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IntrinsicNodeKind { StrComp, StrEquals, StrIndexOf, StrIndexOfChar, AryEq, EncodeISOArray, StrCompressedCopy, StrInflatedCopy }
