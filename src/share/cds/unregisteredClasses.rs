/*
 * Port of OpenJDK 25 HotSpot UnregisteredClasses
 * (share/cds/unregisteredClasses.hpp / unregisteredClasses.cpp)
 */

/// Support for archiving classes loaded by custom class loaders (`UnregisteredClasses`).
#[derive(Clone, Debug, Default)]
pub struct UnregisteredClasses {
    pub entries: Vec<(String, String)>, // (class_name, source_jar)
}

impl UnregisteredClasses {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, class_name: impl Into<String>, source: impl Into<String>) {
        self.entries.push((class_name.into(), source.into()));
    }
}
