/*
 * Port of OpenJDK 25 HotSpot utilities/tribool
 * (share/utilities/tribool.hpp)
 */

/// Three-state boolean (`TriBool`: default/false/true).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TriBool {
    #[default]
    Default,
    False,
    True,
}

impl TriBool {
    pub const fn is_default(self) -> bool {
        matches!(self, TriBool::Default)
    }

    pub const fn as_bool(self) -> bool {
        matches!(self, TriBool::True)
    }
}
