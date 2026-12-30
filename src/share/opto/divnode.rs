/* Port of OpenJDK 25 HotSpot opto/divnode (Div/Mod/UDiv/UMod) */
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DivNodeKind { DivI, DivL, DivF, DivD, ModI, ModL, ModF, ModD, UDivI, UDivL, UModI, UModL }
