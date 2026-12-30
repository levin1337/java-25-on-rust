/*
 * Port of OpenJDK 25 HotSpot allFlags.hpp (share/runtime/flags/allFlags.hpp)
 *
 * Aggregates all flag sets (runtime, GC, compiler, JVMCI, debug) and provides
 * iteration over every registered JVMFlag.
 */

use super::jvmFlag::{JVMFlag, JVMFlagRegistry};

/// Iterates over all declared JVM flags in deterministic (alphabetical) order.
pub fn all_flags() -> Vec<JVMFlag> {
    JVMFlagRegistry::global().read().all_flags()
}

/// Applies `visitor` to every declared flag.
pub fn for_each_flag<F: FnMut(&JVMFlag)>(mut visitor: F) {
    let reg = JVMFlagRegistry::global().read();
    for flag in reg.all_flags() {
        visitor(&flag);
    }
}

/// Returns total number of declared flags in the VM.
pub fn total_flag_count() -> usize {
    JVMFlagRegistry::global().read().len()
}
