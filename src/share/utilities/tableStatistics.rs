/*
 * Port of OpenJDK 25 HotSpot TableStatistics
 * (share/utilities/tableStatistics.hpp / tableStatistics.cpp)
 */

/// Bucket distribution & resize counters for hash tables (`TableStatistics`).
#[derive(Clone, Debug, Default)]
pub struct TableStatistics {
    pub number_of_buckets: usize,
    pub number_of_entries: usize,
    pub maximum_bucket_size: usize,
    pub add_rate: f64,
    pub remove_rate: f64,
}
