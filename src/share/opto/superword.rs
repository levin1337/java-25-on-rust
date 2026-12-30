/*
 * Port of OpenJDK 25 HotSpot opto/superword (SLP Auto-Vectorizer)
 * (share/opto/superword.hpp / superword.cpp)
 */

/// SuperWord SLP packset entry (`Node_List` pack).
#[derive(Clone, Debug, Default)]
pub struct SuperWordPack {
    pub nodes: Vec<u32>,
    pub elem_size_bytes: usize,
}

/// Port of HotSpot C2 `SuperWord` auto-vectorizer.
#[derive(Clone, Debug, Default)]
pub struct SuperWord {
    pub max_vector_size: usize,
    pub packs: Vec<SuperWordPack>,
}

impl SuperWord {
    pub fn new(max_vector_size: usize) -> Self {
        Self {
            max_vector_size,
            packs: Vec::new(),
        }
    }
}
