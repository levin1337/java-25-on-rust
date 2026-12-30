/*
 * Port of OpenJDK 25 HotSpot utilities/globalDefinitions_visCPP
 * (share/utilities/globalDefinitions_visCPP.hpp)
 */

pub const IS_MSVC_TOOLCHAIN: bool = cfg!(target_env = "msvc");
