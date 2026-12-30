/*
 * Port of OpenJDK 25 HotSpot AOTArtifactFinder
 * (share/cds/aotArtifactFinder.hpp / aotArtifactFinder.cpp)
 */

/// Discovers AOT-linked classes, methods, and training data artifacts (`AOTArtifactFinder`).
#[derive(Clone, Debug, Default)]
pub struct AOTArtifactFinder {
    pub discovered_klasses: Vec<String>,
}

impl AOTArtifactFinder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_cached_class(&mut self, name: impl Into<String>) {
        self.discovered_klasses.push(name.into());
    }
}
