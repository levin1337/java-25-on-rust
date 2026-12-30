/*
 * Port of OpenJDK 25 HotSpot ciCallProfile
 * (share/ci/ciCallProfile.hpp / ciCallProfile.cpp)
 */

/// Call-site receiver type profile used for guarded inlining (`ciCallProfile`).
#[derive(Clone, Debug, Default)]
pub struct CiCallProfile {
    pub count: i32,
    pub receiver_count: Vec<(String, i32)>,
    pub morphism: usize,
}

impl CiCallProfile {
    pub fn new(count: i32) -> Self {
        Self {
            count,
            receiver_count: Vec::new(),
            morphism: 0,
        }
    }

    pub fn add_receiver(&mut self, klass_name: impl Into<String>, count: i32) {
        self.receiver_count.push((klass_name.into(), count));
        self.receiver_count.sort_by(|a, b| b.1.cmp(&a.1));
        self.morphism = self.receiver_count.len();
    }

    pub fn is_monomorphic(&self) -> bool {
        self.morphism == 1
    }

    pub fn is_bimorphic(&self) -> bool {
        self.morphism == 2
    }

    pub fn is_megamorphic(&self) -> bool {
        self.morphism > 2
    }

    pub fn receiver_prob(&self, index: usize) -> f32 {
        if self.count <= 0 {
            return 0.0;
        }
        self.receiver_count
            .get(index)
            .map(|(_, c)| (*c as f32) / (self.count as f32))
            .unwrap_or(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ci_call_profile_morphism_and_probability() {
        let mut p = CiCallProfile::new(100);
        p.add_receiver("java/util/ArrayList", 80);
        assert!(p.is_monomorphic());
        p.add_receiver("java/util/LinkedList", 20);
        assert!(p.is_bimorphic());
        assert!((p.receiver_prob(0) - 0.8).abs() < 1e-6);
    }
}
