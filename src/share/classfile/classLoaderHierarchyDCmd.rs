/*
 * Port of OpenJDK 25 HotSpot ClassLoaderHierarchyDCmd
 * (share/classfile/classLoaderHierarchyDCmd.hpp / classLoaderHierarchyDCmd.cpp)
 */

use super::classLoaderStats::ClassLoaderStats;

/// Formatter for `jcmd VM.classloaders` (`ClassLoaderHierarchyDCmd`).
pub struct ClassLoaderHierarchyDCmd;

impl ClassLoaderHierarchyDCmd {
    pub fn format_hierarchy(stats: &[ClassLoaderStats]) -> String {
        let mut out = String::from("+-- <bootstrap>\n");
        for s in stats {
            out.push_str(&format!(
                "      +-- {} (classes: {}, hidden: {})\n",
                s.class_loader_name, s.classes_count, s.hidden_classes_count
            ));
        }
        out
    }
}
