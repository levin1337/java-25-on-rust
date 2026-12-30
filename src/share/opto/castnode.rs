/* Port of OpenJDK 25 HotSpot opto/castnode (CastII/CastLL/CastPP/CheckCastPP/ConstraintCast) */
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CastNodeKind { CastII, CastLL, CastPP, CheckCastPP, CastFF, CastDD }
