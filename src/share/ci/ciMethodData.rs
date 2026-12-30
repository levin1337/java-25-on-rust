/*
 * Port of OpenJDK 25 HotSpot ciMethodData
 * (share/ci/ciMethodData.hpp / ciMethodData.cpp)
 */

use crate::share::oops::methodData::{MethodData, ProfileData};

/// Compiler-thread snapshot of VM `MethodData` (`ciMethodData`).
#[derive(Clone, Debug)]
pub struct CiMethodData {
    pub is_mature: bool,
    pub invocation_count: u32,
    pub backedge_count: u32,
    pub trap_count: u32,
    pub profiles: Vec<ProfileData>,
}

impl CiMethodData {
    pub fn from_method_data(mdo: &MethodData) -> Self {
        Self {
            is_mature: mdo.is_mature(),
            invocation_count: mdo.invocation_counter,
            backedge_count: mdo.backedge_counter,
            trap_count: mdo.tenure_traps,
            profiles: mdo.entries.values().cloned().collect(),
        }
    }

    pub fn bci_to_data(&self, bci: u16) -> Option<&ProfileData> {
        self.profiles.iter().find(|p| p.bci() == bci)
    }
}
