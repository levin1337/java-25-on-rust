/* Port of OpenJDK 25 HotSpot opto/callnode (SafePoint/Call/Allocate/Lock) */
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CallNodeKind { SafePoint, CallStaticJava, CallDynamicJava, CallRuntime, CallLeaf, CallLeafNoFP, Allocate, AllocateArray }
