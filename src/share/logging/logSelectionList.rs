/*
 * Port of OpenJDK 25 HotSpot LogSelectionList
 * (share/logging/logSelectionList.hpp / logSelectionList.cpp)
 */

/// Comma-separated list of `-Xlog` tag=level selections (`LogSelectionList`).
#[derive(Clone, Debug, Default)]
pub struct LogSelectionList {
    pub selections: Vec<(String, String)>,
}

impl LogSelectionList {
    pub fn parse(spec: &str) -> Self {
        let mut selections = Vec::new();
        for item in spec.split(',') {
            let trimmed = item.trim();
            if trimmed.is_empty() {
                continue;
            }
            if let Some((tags, lvl)) = trimmed.split_once('=') {
                selections.push((tags.trim().to_string(), lvl.trim().to_string()));
            } else {
                selections.push((trimmed.to_string(), "info".to_string()));
            }
        }
        Self { selections }
    }
}
