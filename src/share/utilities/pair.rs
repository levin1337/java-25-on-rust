/*
 * Port of OpenJDK 25 HotSpot utilities/pair
 * (share/utilities/pair.hpp)
 */

/// Simple pair type mirroring HotSpot `Pair<F, S>`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Pair<F, S> {
    pub first: F,
    pub second: S,
}

impl<F, S> Pair<F, S> {
    pub const fn new(first: F, second: S) -> Self {
        Self { first, second }
    }
}
