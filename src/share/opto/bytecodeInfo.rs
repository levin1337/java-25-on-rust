/* Port of OpenJDK 25 HotSpot opto/bytecodeInfo (share/opto/bytecodeInfo.cpp) */
/// C2 inlining heuristics (`InlineTree`).
#[derive(Clone, Debug, Default)]
pub struct InlineTree {
    pub inline_level: i32,
    pub method_name: String,
    pub subtrees: Vec<InlineTree>,
}
impl InlineTree {
    pub fn should_inline(bytecode_size: usize, is_hot: bool, inline_level: i32) -> bool {
        if inline_level > 15 {
            return false;
        }
        bytecode_size <= 35 || (is_hot && bytecode_size <= 325)
    }
}
