/*
 * Port of OpenJDK 25 HotSpot AOTClassInitializer
 * (share/cds/aotClassInitializer.hpp / aotClassInitializer.cpp)
 */

/// Determines whether a class can be AOT-initialized during assembly phase (`AOTClassInitializer`).
pub struct AOTClassInitializer;

impl AOTClassInitializer {
    pub fn can_archive_initialized_mirror(class_name: &str) -> bool {
        matches!(
            class_name,
            "java/lang/Object"
                | "java/lang/String"
                | "java/lang/Integer$IntegerCache"
                | "java/lang/Long$LongCache"
                | "java/lang/Boolean"
        )
    }
}
