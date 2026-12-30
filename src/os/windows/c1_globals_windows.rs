//! Port of OpenJDK 25 HotSpot `os/windows/c1_globals_windows.hpp`.
//!
//! Operating-system-dependent flags for the C1 (client) compiler on Windows.
//! OpenJDK 25 defines no Windows-specific C1 overrides beyond shared defaults.

/// Marker type representing Windows-specific C1 compiler global overrides.
pub struct C1GlobalsWindows;
