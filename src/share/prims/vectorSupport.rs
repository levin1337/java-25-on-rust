/*
 * Port of OpenJDK 25 HotSpot VectorSupport (jdk.internal.vm.vector.VectorSupport)
 * (share/prims/vectorSupport.hpp / vectorSupport.cpp)
 */

/// Vector API operation codes (`VectorSupport::VECTOR_OP_*`).
pub struct VectorSupport;

impl VectorSupport {
    pub const VECTOR_OP_ABS: i32 = 0;
    pub const VECTOR_OP_NEG: i32 = 1;
    pub const VECTOR_OP_SQRT: i32 = 2;
    pub const VECTOR_OP_ADD: i32 = 4;
    pub const VECTOR_OP_SUB: i32 = 5;
    pub const VECTOR_OP_MUL: i32 = 6;
    pub const VECTOR_OP_DIV: i32 = 7;
    pub const VECTOR_OP_MIN: i32 = 8;
    pub const VECTOR_OP_MAX: i32 = 9;
    pub const VECTOR_OP_AND: i32 = 10;
    pub const VECTOR_OP_OR: i32 = 11;
    pub const VECTOR_OP_XOR: i32 = 12;

    pub fn get_max_lane_count(elem_size_bytes: usize) -> usize {
        // Default 256-bit (AVX2) max vector width in bytes = 32
        32 / elem_size_bytes.max(1)
    }
}
