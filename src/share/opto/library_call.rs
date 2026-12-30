/* Port of OpenJDK 25 HotSpot opto/library_call (share/opto/library_call.{hpp,cpp}) */
/// C2 intrinsic library call generator (`LibraryCallKit`).
pub struct LibraryCallKit;
impl LibraryCallKit {
    pub fn is_supported_intrinsic(name: &str) -> bool {
        matches!(
            name,
            "java/lang/Math.abs"
                | "java/lang/Math.min"
                | "java/lang/Math.max"
                | "java/lang/Math.sqrt"
                | "java/lang/System.arraycopy"
                | "java/lang/Object.getClass"
        )
    }
}
