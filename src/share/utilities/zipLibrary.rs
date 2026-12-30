/*
 * Port of OpenJDK 25 HotSpot ZipLibrary
 * (share/utilities/zipLibrary.hpp / zipLibrary.cpp)
 */

/// Bridge to the VM's built-in zip/deflate backend (`ZipLibrary`).
pub struct ZipLibrary;

impl ZipLibrary {
    pub fn is_available() -> bool {
        true
    }
}
