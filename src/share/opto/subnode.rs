/* Port of OpenJDK 25 HotSpot opto/subnode (SubI/SubL/Cmp/Bool) */
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoolTest { Eq, Ne, Le, Ge, Lt, Gt, Overflow, NoOverflow }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubNodeKind { SubI, SubL, SubF, SubD, CmpI, CmpU, CmpL, CmpP, CmpF, CmpD, Bool }
