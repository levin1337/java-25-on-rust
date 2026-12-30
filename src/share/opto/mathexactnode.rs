/* Port of OpenJDK 25 HotSpot opto/mathexactnode (AddExact/SubExact/MulExact) */
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MathExactNodeKind { AddExactI, AddExactL, SubExactI, SubExactL, MulExactI, MulExactL, NegExactI, NegExactL }
