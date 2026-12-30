/*
 * Port of OpenJDK 25 HotSpot utilities/compilerWarnings_visCPP
 * (share/utilities/compilerWarnings_visCPP.hpp)
 */

pub const COMPILER_WARNINGS_VISCPP: bool = cfg!(target_env = "msvc");
