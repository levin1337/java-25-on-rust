/*
 * Port of OpenJDK 25 HotSpot ModuleEntry / ModuleEntryTable
 * (share/classfile/moduleEntry.hpp / moduleEntry.cpp)
 */

use std::collections::{HashMap, HashSet};

/// JPMS module descriptor (`ModuleEntry`).
#[derive(Clone, Debug)]
pub struct JpmsModuleEntry {
    pub name: Option<String>,
    pub version: Option<String>,
    pub location: Option<String>,
    pub is_open: bool,
    pub can_read_all_unnamed: bool,
    pub reads: HashSet<String>,
}

impl JpmsModuleEntry {
    pub fn new_named(name: impl Into<String>, is_open: bool) -> Self {
        Self {
            name: Some(name.into()),
            version: None,
            location: None,
            is_open,
            can_read_all_unnamed: false,
            reads: HashSet::new(),
        }
    }

    pub fn new_unnamed() -> Self {
        Self {
            name: None,
            version: None,
            location: None,
            is_open: true,
            can_read_all_unnamed: true,
            reads: HashSet::new(),
        }
    }

    pub fn is_named(&self) -> bool {
        self.name.is_some()
    }

    pub fn add_read(&mut self, target_module: Option<&str>) {
        match target_module {
            None => self.can_read_all_unnamed = true,
            Some(name) => {
                self.reads.insert(name.to_string());
            }
        }
    }

    pub fn can_read(&self, target_module: Option<&str>) -> bool {
        if !self.is_named() {
            return true;
        }
        match target_module {
            None => self.can_read_all_unnamed,
            Some(name) => self.name.as_deref() == Some(name) || self.reads.contains(name),
        }
    }
}

/// Port of HotSpot `ModuleEntryTable`.
#[derive(Clone, Debug, Default)]
pub struct ModuleEntryTable {
    modules: HashMap<String, JpmsModuleEntry>,
}

impl ModuleEntryTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_module(&mut self, entry: JpmsModuleEntry) {
        if let Some(ref name) = entry.name {
            self.modules.insert(name.clone(), entry);
        }
    }

    pub fn lookup(&self, name: &str) -> Option<&JpmsModuleEntry> {
        self.modules.get(name)
    }

    pub fn lookup_mut(&mut self, name: &str) -> Option<&mut JpmsModuleEntry> {
        self.modules.get_mut(name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_entry_reads_semantics() {
        let mut m = JpmsModuleEntry::new_named("app.mod", false);
        assert!(m.can_read(Some("app.mod")));
        assert!(!m.can_read(Some("java.sql")));
        assert!(!m.can_read(None));
        m.add_read(Some("java.sql"));
        m.add_read(None);
        assert!(m.can_read(Some("java.sql")));
        assert!(m.can_read(None));
    }
}
