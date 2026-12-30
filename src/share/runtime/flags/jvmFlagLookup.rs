/*
 * Port of OpenJDK 25 HotSpot JVMFlagLookup (share/runtime/flags/jvmFlagLookup.hpp / jvmFlagLookup.cpp)
 *
 * Hash-bucketed lookup table mapping flag names to JVMFlag entries using
 * HotSpot's 277-bucket polynomial hash (h = 31 * h + byte).
 */

use super::jvmFlag::{JVMFlag, JVMFlagRegistry};

pub struct JVMFlagLookup {
    buckets: Vec<Vec<(u16, String)>>,
}

impl JVMFlagLookup {
    pub const NUM_BUCKETS: usize = 277;

    /// Computes HotSpot's exact polynomial hash over a flag name.
    pub const fn hash_code(s: &str) -> u32 {
        let bytes = s.as_bytes();
        let mut h: u32 = 0;
        let mut i = 0;
        while i < bytes.len() {
            h = h.wrapping_mul(31).wrapping_add(bytes[i] as u32);
            i += 1;
        }
        h
    }

    /// Builds a lookup table snapshot from the current global flag registry.
    pub fn build_from_registry() -> Self {
        let mut buckets: Vec<Vec<(u16, String)>> = vec![Vec::new(); Self::NUM_BUCKETS];
        let reg = JVMFlagRegistry::global().read();
        for flag in reg.all_flags() {
            let hash = Self::hash_code(&flag.name);
            let bucket_idx = (hash as usize) % Self::NUM_BUCKETS;
            buckets[bucket_idx].push((hash as u16, flag.name));
        }
        Self { buckets }
    }

    /// Looks up a flag name in the bucketed table and returns its current `JVMFlag` snapshot.
    pub fn find_in_table(&self, flag_name: &str) -> Option<JVMFlag> {
        let hash = Self::hash_code(flag_name);
        let bucket_idx = (hash as usize) % Self::NUM_BUCKETS;
        let hash16 = hash as u16;
        for (entry_hash, name) in &self.buckets[bucket_idx] {
            if *entry_hash == hash16 && name == flag_name {
                return JVMFlagRegistry::global()
                    .read()
                    .find_declared(flag_name)
                    .cloned();
            }
        }
        None
    }

    /// Static lookup matching `JVMFlagLookup::find(const char*, size_t)`.
    pub fn find(flag_name: &str) -> Option<JVMFlag> {
        JVMFlagRegistry::global()
            .read()
            .find_declared(flag_name)
            .cloned()
    }
}
