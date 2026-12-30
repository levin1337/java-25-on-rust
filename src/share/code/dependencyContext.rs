/*
 * Port of OpenJDK 25 HotSpot DependencyContext
 * (share/code/dependencyContext.hpp / dependencyContext.cpp)
 *
 * Tracks nmethod buckets dependent on a Klass or CallSite for invalidation.
 */

/// Single nmethod dependency bucket (`nmethodBucket`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NMethodBucket {
    pub nmethod_id: usize,
    pub count: i32,
}

/// Port of HotSpot `DependencyContext`.
#[derive(Clone, Debug, Default)]
pub struct DependencyContext {
    buckets: Vec<NMethodBucket>,
    cleaned: bool,
}

impl DependencyContext {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_dependent_nmethod(&mut self, nmethod_id: usize) {
        if let Some(b) = self.buckets.iter_mut().find(|b| b.nmethod_id == nmethod_id) {
            b.count += 1;
        } else {
            self.buckets.push(NMethodBucket {
                nmethod_id,
                count: 1,
            });
        }
        self.cleaned = false;
    }

    pub fn remove_dependent_nmethod(&mut self, nmethod_id: usize) -> bool {
        if let Some(pos) = self.buckets.iter().position(|b| b.nmethod_id == nmethod_id) {
            self.buckets[pos].count -= 1;
            if self.buckets[pos].count <= 0 {
                self.buckets.swap_remove(pos);
            }
            true
        } else {
            false
        }
    }

    pub fn mark_dependent_nmethods(&self) -> Vec<usize> {
        self.buckets.iter().map(|b| b.nmethod_id).collect()
    }

    pub fn remove_all_dependents(&mut self) -> usize {
        let n = self.buckets.len();
        self.buckets.clear();
        self.cleaned = true;
        n
    }

    pub fn len(&self) -> usize {
        self.buckets.len()
    }

    pub fn is_empty(&self) -> bool {
        self.buckets.is_empty()
    }
}
