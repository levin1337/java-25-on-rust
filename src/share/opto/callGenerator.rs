/* Port of OpenJDK 25 HotSpot opto/callGenerator (share/opto/callGenerator.{hpp,cpp}) */
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CallGeneratorKind {
    Direct,
    Inline,
    Predicted,
    LateInline,
    Intrinsic,
    Virtual,
}
#[derive(Clone, Debug)]
pub struct CallGenerator {
    pub kind: CallGeneratorKind,
    pub callee_name: String,
    pub is_virtual: bool,
}
