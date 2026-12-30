/*
 * Port of OpenJDK 25 HotSpot opto/vtransform (OpenJDK 25 Vector Transform Graph)
 * (share/opto/vtransform.hpp / vtransform.cpp)
 */

/// Vector transform graph (`VTransform`) introduced in OpenJDK 25 C2 auto-vectorization.
#[derive(Clone, Debug, Default)]
pub struct VTransform {
    pub node_count: usize,
}
