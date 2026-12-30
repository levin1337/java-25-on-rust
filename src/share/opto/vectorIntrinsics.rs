/* Port of OpenJDK 25 HotSpot opto/vectorIntrinsics (share/opto/vectorIntrinsics.cpp) */
pub struct VectorIntrinsics;
impl VectorIntrinsics {
    pub fn is_vector_intrinsic(name: &str) -> bool {
        name.starts_with("jdk/internal/vm/vector/VectorSupport")
    }
}
