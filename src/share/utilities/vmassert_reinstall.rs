/*
 * Port of OpenJDK 25 HotSpot utilities/vmassert_reinstall
 * (share/utilities/vmassert_reinstall.hpp)
 */

pub const VMASSERT_ACTIVE: bool = cfg!(debug_assertions);
