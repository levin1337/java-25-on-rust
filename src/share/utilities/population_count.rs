/*
 * Port of OpenJDK 25 HotSpot utilities/population_count
 * (share/utilities/population_count.hpp)
 */

#[inline]
pub const fn population_count_u32(x: u32) -> u32 {
    x.count_ones()
}

#[inline]
pub const fn population_count_u64(x: u64) -> u32 {
    x.count_ones()
}
