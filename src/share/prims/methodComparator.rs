/*
 * Port of OpenJDK 25 HotSpot MethodComparator (JVMTI RedefineClasses EMCP check)
 * (share/prims/methodComparator.hpp / methodComparator.cpp)
 */

/// Bytecode equivalence checker for JVMTI `RedefineClasses` (`MethodComparator`).
pub struct MethodComparator;

impl MethodComparator {
    /// Returns `true` if two methods have identical bytecode streams (EMCP fast check).
    pub fn methods_emcp(old_code: &[u8], new_code: &[u8]) -> bool {
        old_code == new_code
    }
}
