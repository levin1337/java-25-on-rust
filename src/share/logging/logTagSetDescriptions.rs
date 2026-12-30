/*
 * Port of OpenJDK 25 HotSpot LogTagSetDescriptions
 * (share/logging/logTagSetDescriptions.hpp / logTagSetDescriptions.cpp)
 */

/// Human-readable descriptions for `-Xlog:help` tag-set documentation (`LogTagSetDescriptions`).
pub const LOG_TAG_SET_DESCRIPTIONS: &[(&str, &str)] = &[
    ("gc", "Basic garbage collection logging"),
    ("gc+heap", "Heap usage before and after GC"),
    ("class+load", "Class loading events"),
    ("class+unload", "Class unloading events"),
    ("jit+compilation", "JIT compilation events"),
    ("cds", "Class Data Sharing / AOT cache events"),
    ("safepoint", "Safepoint synchronization events"),
];
