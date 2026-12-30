/*
 * Port of OpenJDK 25 HotSpot LoaderConstraintTable
 * (share/classfile/loaderConstraints.hpp / loaderConstraints.cpp)
 *
 * Enforces JVMS 5.3.4 type-safety loader constraints across class loaders.
 */

use std::collections::{HashMap, HashSet};

/// Single loader constraint equivalence class for a class name (`LoaderConstraintEntry`).
#[derive(Clone, Debug)]
pub struct LoaderConstraintEntry {
    pub class_name: String,
    pub klass_ptr: Option<usize>,
    pub loaders: HashSet<usize>,
}

/// Port of HotSpot `LoaderConstraintTable`.
#[derive(Clone, Debug, Default)]
pub struct LoaderConstraintTable {
    constraints: HashMap<String, Vec<LoaderConstraintEntry>>,
}

impl LoaderConstraintTable {
    pub fn new() -> Self {
        Self::default()
    }

    /// Add or merge a loader constraint between `loader1` and `loader2` for `class_name`.
    /// Returns `Err` (`LinkageError`) if the two loaders have already resolved different classes.
    pub fn add_entry(
        &mut self,
        class_name: &str,
        klass1: Option<usize>,
        loader1: usize,
        klass2: Option<usize>,
        loader2: usize,
    ) -> Result<(), String> {
        if let (Some(k1), Some(k2)) = (klass1, klass2)
            && k1 != k2
        {
            return Err(format!("loader constraint violation for class {class_name}"));
        }
        let resolved = klass1.or(klass2);
        let list = self.constraints.entry(class_name.to_string()).or_default();

        let idx1 = list.iter().position(|e| e.loaders.contains(&loader1));
        let idx2 = list.iter().position(|e| e.loaders.contains(&loader2));

        match (idx1, idx2) {
            (Some(i1), Some(i2)) if i1 == i2 => {
                if let (Some(existing), Some(new_k)) = (list[i1].klass_ptr, resolved)
                    && existing != new_k
                {
                    return Err(format!("loader constraint violation for class {class_name}"));
                }
                if list[i1].klass_ptr.is_none() {
                    list[i1].klass_ptr = resolved;
                }
            }
            (Some(i1), Some(i2)) => {
                let (lo, hi) = if i1 < i2 { (i1, i2) } else { (i2, i1) };
                let k_lo = list[lo].klass_ptr;
                let k_hi = list[hi].klass_ptr;
                if let (Some(a), Some(b)) = (k_lo, k_hi)
                    && a != b
                {
                    return Err(format!("loader constraint violation for class {class_name}"));
                }
                let merged_k = k_lo.or(k_hi).or(resolved);
                let removed = list.remove(hi);
                list[lo].loaders.extend(removed.loaders);
                list[lo].klass_ptr = merged_k;
            }
            (Some(i1), None) => {
                if let (Some(existing), Some(new_k)) = (list[i1].klass_ptr, resolved)
                    && existing != new_k
                {
                    return Err(format!("loader constraint violation for class {class_name}"));
                }
                if list[i1].klass_ptr.is_none() {
                    list[i1].klass_ptr = resolved;
                }
                list[i1].loaders.insert(loader2);
            }
            (None, Some(i2)) => {
                if let (Some(existing), Some(new_k)) = (list[i2].klass_ptr, resolved)
                    && existing != new_k
                {
                    return Err(format!("loader constraint violation for class {class_name}"));
                }
                if list[i2].klass_ptr.is_none() {
                    list[i2].klass_ptr = resolved;
                }
                list[i2].loaders.insert(loader1);
            }
            (None, None) => {
                let mut loaders = HashSet::new();
                loaders.insert(loader1);
                loaders.insert(loader2);
                list.push(LoaderConstraintEntry {
                    class_name: class_name.to_string(),
                    klass_ptr: resolved,
                    loaders,
                });
            }
        }
        Ok(())
    }

    pub fn check_or_update(&mut self, class_name: &str, loader: usize, klass_ptr: usize) -> Result<(), String> {
        if let Some(list) = self.constraints.get_mut(class_name) {
            for entry in list {
                if entry.loaders.contains(&loader) {
                    if let Some(existing) = entry.klass_ptr {
                        if existing != klass_ptr {
                            return Err(format!(
                                "loader constraint violation: class {class_name} already bound"
                            ));
                        }
                    } else {
                        entry.klass_ptr = Some(klass_ptr);
                    }
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loader_constraints_detect_conflicting_klasses() {
        let mut t = LoaderConstraintTable::new();
        t.add_entry("Foo", None, 1, None, 2).unwrap();
        t.check_or_update("Foo", 1, 0x1000).unwrap();
        assert!(t.check_or_update("Foo", 2, 0x2000).is_err());
        assert!(t.check_or_update("Foo", 2, 0x1000).is_ok());
    }
}
