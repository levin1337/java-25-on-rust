//! Port of OpenJDK 25 HotSpot `os/windows/c2_globals_windows.hpp`.
//!
//! Operating-system-dependent flags for the C2 (server) compiler on Windows.
//! OpenJDK 25 defines no Windows-specific C2 overrides beyond shared defaults.

/// Marker type representing Windows-specific C2 compiler global overrides.
pub struct C2GlobalsWindows;
