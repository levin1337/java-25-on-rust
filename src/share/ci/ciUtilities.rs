/*
 * Port of OpenJDK 25 HotSpot ciUtilities
 * (share/ci/ciUtilities.hpp / ciUtilities.cpp)
 */

/// Basic-type to JVM descriptor char helper (`type2char` in CI).
#[inline]
pub const fn type_to_char(tag: u8) -> char {
    match tag {
        4 => 'Z',
        5 => 'C',
        6 => 'F',
        7 => 'D',
        8 => 'B',
        9 => 'S',
        10 => 'I',
        11 => 'J',
        12 => 'L',
        13 => '[',
        14 => 'V',
        _ => '?',
    }
}
