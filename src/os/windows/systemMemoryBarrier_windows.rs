//! Port of OpenJDK 25 HotSpot `os/windows/systemMemoryBarrier_windows.hpp`
//! and `systemMemoryBarrier_windows.cpp`.
//!
//! Process-wide asymmetric memory barrier via Win32 `FlushProcessWriteBuffers()`.

#[link(name = "kernel32")]
unsafe extern "system" {
    fn FlushProcessWriteBuffers();
}

/// Port of HotSpot `WindowsSystemMemoryBarrier`.
pub struct WindowsSystemMemoryBarrier;

impl WindowsSystemMemoryBarrier {
    /// Mirrors `WindowsSystemMemoryBarrier::initialize()`.
    #[inline]
    pub fn initialize() -> bool {
        true
    }

    /// Mirrors `WindowsSystemMemoryBarrier::emit()`.
    ///
    /// Executes a memory barrier on every processor currently running a thread
    /// of this process via `FlushProcessWriteBuffers()`.
    #[inline]
    pub fn emit() {
        unsafe {
            FlushProcessWriteBuffers();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_system_memory_barrier() {
        assert!(WindowsSystemMemoryBarrier::initialize());
        WindowsSystemMemoryBarrier::emit();
    }
}
