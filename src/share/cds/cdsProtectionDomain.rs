/*
 * Port of OpenJDK 25 HotSpot CDSProtectionDomain
 * (share/cds/cdsProtectionDomain.hpp / cdsProtectionDomain.cpp)
 */

/// Cached `ProtectionDomain` / `CodeSource` table for shared classes (`CDSProtectionDomain`).
#[derive(Clone, Debug, Default)]
pub struct CDSProtectionDomain {
    pub cached_domains: Vec<(String, usize)>,
}

impl CDSProtectionDomain {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get_or_register(&mut self, path: &str, domain_handle: usize) -> usize {
        if let Some((_, h)) = self.cached_domains.iter().find(|(p, _)| p == path) {
            return *h;
        }
        self.cached_domains.push((path.to_string(), domain_handle));
        domain_handle
    }
}
