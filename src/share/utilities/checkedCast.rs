/*
 * Port of OpenJDK 25 HotSpot utilities/checkedCast
 * (share/utilities/checkedCast.hpp)
 */

/// Checked narrowing cast (`checked_cast<T>`).
#[inline]
pub fn checked_cast<T, U>(val: U) -> T
where
    T: TryFrom<U>,
    T::Error: std::fmt::Debug,
{
    T::try_from(val).expect("checked_cast overflow")
}
