/*
 * Port of OpenJDK 25 HotSpot ElfFuncDescTable
 * (share/utilities/elfFuncDescTable.hpp / elfFuncDescTable.cpp)
 */

/// ELF `.opd` function descriptor table (`ElfFuncDescTable`, PPC64 ABI v1).
#[derive(Clone, Debug, Default)]
pub struct ElfFuncDescTable;
