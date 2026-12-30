/*
 * Port of OpenJDK 25 HotSpot AOTLinkedClassBulkLoader
 * (share/cds/aotLinkedClassBulkLoader.hpp / aotLinkedClassBulkLoader.cpp)
 */

use super::aotLinkedClassTable::AOTLinkedClassTable;

/// Bulk-loads pre-linked AOT classes at VM startup (`AOTLinkedClassBulkLoader`).
pub struct AOTLinkedClassBulkLoader;

impl AOTLinkedClassBulkLoader {
    pub fn preload_classes(table: &AOTLinkedClassTable) -> usize {
        table.total_classes()
    }
}
