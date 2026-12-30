/*
 * Port of OpenJDK 25 HotSpot DumpTimeClassInfo
 * (share/cds/dumpTimeClassInfo.hpp / dumpTimeClassInfo.cpp)
 */

/// Per-class metadata collected during CDS/AOT dump time (`DumpTimeClassInfo`).
#[derive(Clone, Debug, Default)]
pub struct DumpTimeClassInfo {
    pub klass_name: String,
    pub is_excluded: bool,
    pub is_hidden: bool,
    pub has_checked_exclusion: bool,
    pub verifier_constraints: Vec<(String, String)>,
}

impl DumpTimeClassInfo {
    pub fn new(klass_name: impl Into<String>) -> Self {
        Self {
            klass_name: klass_name.into(),
            ..Self::default()
        }
    }

    pub fn add_verification_constraint(&mut self, from_class: impl Into<String>, to_class: impl Into<String>) {
        self.verifier_constraints.push((from_class.into(), to_class.into()));
    }
}
