/*
 * Port of OpenJDK 25 HotSpot ClassLoaderExt
 * (share/classfile/classLoaderExt.hpp / classLoaderExt.cpp)
 */

/// CDS/AppCDS extension hooks for `ClassLoader` (`ClassLoaderExt`).
pub struct ClassLoaderExt;

impl ClassLoaderExt {
    pub fn app_classpath_entries_count(cp: &str) -> usize {
        if cp.is_empty() {
            0
        } else {
            cp.split(';').filter(|s| !s.is_empty()).count()
        }
    }
}
