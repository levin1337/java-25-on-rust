/*
 * Port of OpenJDK 25 HotSpot AllStatic (share/memory/allStatic.hpp)
 *
 * Marker base for utility namespaces/types whose methods are purely static
 * and that are never meant to be instantiated.
 */

/// Marker trait for HotSpot `AllStatic` classes — types that only expose
/// associated functions/constants and cannot be instantiated.
pub trait AllStatic {}

/// Zero-sized uninhabited marker type that can be embedded as a private field
/// to prevent instantiation of an `AllStatic` struct.
#[derive(Debug)]
pub enum AllStaticMarker {}
