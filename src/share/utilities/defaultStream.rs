/*
 * Port of OpenJDK 25 HotSpot defaultStream
 * (share/utilities/defaultStream.hpp)
 */

/// Default VM output stream (`defaultStream`).
pub struct DefaultStream;

impl DefaultStream {
    pub fn write_str(s: &str) {
        print!("{s}");
    }
}
