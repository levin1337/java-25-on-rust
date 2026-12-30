/*
 * Port of OpenJDK 25 HotSpot utilities/sizes
 * (share/utilities/sizes.hpp)
 */

/// Strongly-typed byte offset (`ByteSize`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ByteSize(pub i32);

/// Strongly-typed word offset (`WordSize`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WordSize(pub i32);

#[inline]
pub const fn in_byte_size(bytes: i32) -> ByteSize {
    ByteSize(bytes)
}

#[inline]
pub const fn in_bytes(bs: ByteSize) -> i32 {
    bs.0
}

#[inline]
pub const fn in_word_size(words: i32) -> WordSize {
    WordSize(words)
}

#[inline]
pub const fn in_words(ws: WordSize) -> i32 {
    ws.0
}
