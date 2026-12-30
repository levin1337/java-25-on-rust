/* Port of OpenJDK 25 HotSpot opto/addnode (AddI/AddL/AddF/AddD/Or/Xor/Max/Min) */
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AddNodeKind { AddI, AddL, AddF, AddD, OrI, OrL, XorI, XorL, MaxI, MinI }
