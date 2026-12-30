/*
 * Port of OpenJDK 25 HotSpot gc/g1/g1RegionToSpaceMapper
 * (share/gc/g1/g1RegionToSpaceMapper.hpp / g1RegionToSpaceMapper.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/g1/g1RegionToSpaceMapper.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct G1RegionToSpaceMapper;

impl G1RegionToSpaceMapper {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/g1/g1RegionToSpaceMapper";
}