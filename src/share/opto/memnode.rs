/* Port of OpenJDK 25 HotSpot opto/memnode (Load/Store/MemBar/MergeMem) */
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemOrd { Unordered, Acquire, Release, SeqCst }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemNodeKind { LoadB, LoadS, LoadI, LoadL, LoadF, LoadD, LoadP, LoadN, StoreB, StoreC, StoreI, StoreL, StoreF, StoreD, StoreP, StoreN, MemBar, MergeMem }
