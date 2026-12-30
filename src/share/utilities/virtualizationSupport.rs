/*
 * Port of OpenJDK 25 HotSpot VirtualizationSupport
 * (share/utilities/virtualizationSupport.hpp / virtualizationSupport.cpp)
 */

/// Hypervisor/virtualization detection metadata (`VirtualizationSupport`).
pub struct VirtualizationSupport;

impl VirtualizationSupport {
    pub fn initialize() {}

    pub fn has_extended_info() -> bool {
        false
    }
}
