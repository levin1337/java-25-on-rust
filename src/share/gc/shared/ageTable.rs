/*
 * Port of OpenJDK 25 HotSpot AgeTable (Generational Survivor Tenuring Histogram)
 * (share/gc/shared/ageTable.hpp / ageTable.cpp)
 */

/// Tracks surviving bytes per object age `1..=15` and computes dynamic tenuring threshold (`AgeTable`).
#[derive(Clone, Debug)]
pub struct AgeTable {
    sizes: [usize; Self::TABLE_SIZE],
}

impl Default for AgeTable {
    fn default() -> Self {
        Self::new()
    }
}

impl AgeTable {
    pub const TABLE_SIZE: usize = 16;

    pub fn new() -> Self {
        Self {
            sizes: [0; Self::TABLE_SIZE],
        }
    }

    pub fn clear(&mut self) {
        self.sizes.fill(0);
    }

    pub fn add(&mut self, age: usize, word_size: usize) {
        let idx = age.min(Self::TABLE_SIZE - 1);
        self.sizes[idx] += word_size;
    }

    pub fn merge(&mut self, other: &Self) {
        for i in 0..Self::TABLE_SIZE {
            self.sizes[i] += other.sizes[i];
        }
    }

    /// Compute HotSpot tenuring threshold given `desired_survivor_size` and `max_tenuring_threshold`.
    pub fn compute_tenuring_threshold(&self, desired_survivor_size: usize, max_tenuring_threshold: usize) -> usize {
        let mut total = 0usize;
        for age in 1..Self::TABLE_SIZE {
            total += self.sizes[age];
            if total > desired_survivor_size {
                return age.min(max_tenuring_threshold);
            }
        }
        max_tenuring_threshold.min(Self::TABLE_SIZE - 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn age_table_computes_tenuring_threshold() {
        let mut t = AgeTable::new();
        t.add(1, 300);
        t.add(2, 300);
        t.add(3, 500);
        assert_eq!(t.compute_tenuring_threshold(500, 15), 2);
        assert_eq!(t.compute_tenuring_threshold(2000, 15), 15);
    }
}
