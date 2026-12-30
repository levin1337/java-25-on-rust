/*
 * Port of OpenJDK 25 HotSpot JvmtiCodeBlobEvents
 * (share/prims/jvmtiCodeBlobEvents.hpp / jvmtiCodeBlobEvents.cpp)
 */

/// Address location mapping entry (`jvmtiAddrLocationMap`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JvmtiAddrLocationMap {
    pub start_address: usize,
    pub location: i64,
}

/// Port of HotSpot `JvmtiCodeBlobEvents`.
pub struct JvmtiCodeBlobEvents;

impl JvmtiCodeBlobEvents {
    pub fn build_jvmti_addr_location_map(pc_bci_pairs: &[(usize, i64)]) -> Vec<JvmtiAddrLocationMap> {
        pc_bci_pairs
            .iter()
            .map(|&(start_address, location)| JvmtiAddrLocationMap {
                start_address,
                location,
            })
            .collect()
    }
}
