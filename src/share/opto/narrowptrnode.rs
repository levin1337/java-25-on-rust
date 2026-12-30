/* Port of OpenJDK 25 HotSpot opto/narrowptrnode (EncodeP/DecodeN/EncodePKlass/DecodeNKlass) */
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NarrowPtrNodeKind { EncodeP, DecodeN, DecodeNNotNull, EncodePKlass, DecodeNKlass }
