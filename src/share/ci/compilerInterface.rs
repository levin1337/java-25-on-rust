/*
 * Port of OpenJDK 25 HotSpot compilerInterface
 * (share/ci/compilerInterface.hpp)
 *
 * Umbrella re-export of the entire Compiler Interface (CI) surface.
 */

pub use super::bcEscapeAnalyzer::{BCEscapeAnalyzer, EscapeState};
pub use super::ciClassList::*;
pub use super::ciStreams::{CiExceptionHandlerStream, CiSignatureStream};
pub use super::ciSymbols::CiSymbols;
