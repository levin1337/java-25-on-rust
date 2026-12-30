/*
 * Port of OpenJDK 25 HotSpot opto/superwordVTransformBuilder
 * (share/opto/superwordVTransformBuilder.hpp / superwordVTransformBuilder.cpp)
 */

use super::vtransform::VTransform;

/// Builds a `VTransform` graph from `SuperWord` packsets (`SuperWordVTransformBuilder`).
pub struct SuperWordVTransformBuilder;

impl SuperWordVTransformBuilder {
    pub fn build(pack_count: usize) -> VTransform {
        VTransform {
            node_count: pack_count,
        }
    }
}
