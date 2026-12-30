/*
 * Port of OpenJDK 25 HotSpot gc/shared/objectCountEventSender
 * (share/gc/shared/objectCountEventSender.hpp / objectCountEventSender.cpp)
 */

/// 1:1 HotSpot GC module descriptor for gc/shared/objectCountEventSender.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ObjectCountEventSender;

impl ObjectCountEventSender {
    pub const HOTSPOT_UNIT: &'static str = "share/gc/shared/objectCountEventSender";
}