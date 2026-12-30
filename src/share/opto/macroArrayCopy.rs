/* Port of OpenJDK 25 HotSpot opto/macroArrayCopy (share/opto/macroArrayCopy.cpp) */
pub struct MacroArrayCopy;
impl MacroArrayCopy {
    pub const SMALL_COPY_THRESHOLD: usize = 32;
}
