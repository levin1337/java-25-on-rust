/*
 * Port of OpenJDK 25 HotSpot AOTClassFilter
 * (share/cds/aotClassFilter.hpp / aotClassFilter.cpp)
 */

/// Filters which classes are eligible for AOT linking & caching (`AOTClassFilter`).
pub struct AOTClassFilter;

impl AOTClassFilter {
    pub fn is_aot_tooling_class(class_name: &str) -> bool {
        class_name.starts_with("jdk/internal/misc/CDS")
    }
}
