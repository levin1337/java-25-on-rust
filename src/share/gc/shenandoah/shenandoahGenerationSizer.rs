/*
 * Port of OpenJDK 25 HotSpot gc/shenandoah/shenandoahGenerationSizer
 * (share/gc/shenandoah/shenandoahGenerationSizer.hpp / shenandoahGenerationSizer.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shenandoah/shenandoahGenerationSizer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShenandoahGenerationSizer;

impl ShenandoahGenerationSizer {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shenandoah/shenandoahGenerationSizer";
}