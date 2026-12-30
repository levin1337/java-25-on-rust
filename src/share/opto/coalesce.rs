/*
 * Port of OpenJDK 25 HotSpot opto/coalesce (Aggressive & Conservative Coalescing)
 * (share/opto/coalesce.hpp / coalesce.cpp)
 */

/// Port of HotSpot C2 `PhaseAggressiveCoalesce` / `PhaseConservativeCoalesce`.
pub struct PhaseCoalesce;

impl PhaseCoalesce {
    pub fn can_coalesce(interferes: bool) -> bool {
        !interferes
    }
}
