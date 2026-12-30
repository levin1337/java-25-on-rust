/*
 * Port of OpenJDK 25 HotSpot SystemMemoryBarrier
 * (share/utilities/systemMemoryBarrier.hpp)
 */

/// Process-wide asymmetric memory barrier (`SystemMemoryBarrier::emit`).
pub struct SystemMemoryBarrier;

impl SystemMemoryBarrier {
    pub fn initialize() -> bool {
        true
    }

    pub fn emit() {
        #[cfg(windows)]
        crate::os::windows::systemMemoryBarrier_windows::WindowsSystemMemoryBarrier::emit();
        #[cfg(not(windows))]
        std::sync::atomic::fence(std::sync::atomic::Ordering::SeqCst);
    }
}
