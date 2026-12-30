/*
 * Port of OpenJDK 25 HotSpot AOTLinkedClassTable
 * (share/cds/aotLinkedClassTable.hpp / aotLinkedClassTable.cpp)
 */

/// Categorized table of pre-linked AOT classes (`AOTLinkedClassTable`).
#[derive(Clone, Debug, Default)]
pub struct AOTLinkedClassTable {
    pub boot1: Vec<String>,
    pub boot2: Vec<String>,
    pub platform: Vec<String>,
    pub app: Vec<String>,
}

impl AOTLinkedClassTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn total_classes(&self) -> usize {
        self.boot1.len() + self.boot2.len() + self.platform.len() + self.app.len()
    }
}
