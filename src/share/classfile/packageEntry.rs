/*
 * Port of OpenJDK 25 HotSpot PackageEntry / PackageEntryTable
 * (share/classfile/packageEntry.hpp / packageEntry.cpp)
 */

use std::collections::{HashMap, HashSet};

/// JPMS package visibility & export record (`PackageEntry`).
#[derive(Clone, Debug)]
pub struct JpmsPackageEntry {
    pub name: String,
    pub module_name: Option<String>,
    pub is_exported_unqualified: bool,
    pub is_exported_all_unnamed: bool,
    pub qualified_exports: HashSet<String>,
}

impl JpmsPackageEntry {
    pub fn new(name: impl Into<String>, module_name: Option<String>) -> Self {
        Self {
            name: name.into(),
            module_name,
            is_exported_unqualified: false,
            is_exported_all_unnamed: false,
            qualified_exports: HashSet::new(),
        }
    }

    pub fn set_unqual_exported(&mut self) {
        self.is_exported_unqualified = true;
        self.is_exported_all_unnamed = true;
    }

    pub fn set_exported_all_unnamed(&mut self) {
        self.is_exported_all_unnamed = true;
    }

    pub fn add_qexport(&mut self, target_module: impl Into<String>) {
        self.qualified_exports.insert(target_module.into());
    }

    pub fn is_exported_to(&self, target_module: Option<&str>) -> bool {
        if self.is_exported_unqualified {
            return true;
        }
        match target_module {
            None => self.is_exported_all_unnamed,
            Some(m) => self.module_name.as_deref() == Some(m) || self.qualified_exports.contains(m),
        }
    }
}

/// Port of HotSpot `PackageEntryTable`.
#[derive(Clone, Debug, Default)]
pub struct PackageEntryTable {
    packages: HashMap<String, JpmsPackageEntry>,
}

impl PackageEntryTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_package(&mut self, entry: JpmsPackageEntry) {
        self.packages.insert(entry.name.clone(), entry);
    }

    pub fn lookup(&self, name: &str) -> Option<&JpmsPackageEntry> {
        self.packages.get(name)
    }

    pub fn lookup_mut(&mut self, name: &str) -> Option<&mut JpmsPackageEntry> {
        self.packages.get_mut(name)
    }
}
