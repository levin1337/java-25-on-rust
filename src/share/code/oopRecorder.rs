/*
 * Port of OpenJDK 25 HotSpot OopRecorder
 * (share/code/oopRecorder.hpp / oopRecorder.cpp)
 *
 * Records oop and Metadata* constants embedded in compiled nmethods.
 */

/// Port of HotSpot `OopRecorder`.
#[derive(Clone, Debug, Default)]
pub struct OopRecorder {
    oops: Vec<usize>,
    metadata: Vec<usize>,
    frozen: bool,
}

impl OopRecorder {
    pub fn new() -> Self {
        Self {
            oops: Vec::new(),
            metadata: Vec::new(),
            frozen: false,
        }
    }

    pub fn allocate_oop_index(&mut self, oop_handle: usize) -> i32 {
        assert!(!self.frozen, "OopRecorder is frozen");
        self.oops.push(oop_handle);
        self.oops.len() as i32 // 1-based index (0 == null)
    }

    pub fn find_index(&mut self, oop_handle: usize) -> i32 {
        if oop_handle == 0 {
            return 0;
        }
        if let Some(pos) = self.oops.iter().position(|&h| h == oop_handle) {
            return (pos + 1) as i32;
        }
        self.allocate_oop_index(oop_handle)
    }

    pub fn allocate_metadata_index(&mut self, meta_ptr: usize) -> i32 {
        assert!(!self.frozen, "OopRecorder is frozen");
        self.metadata.push(meta_ptr);
        self.metadata.len() as i32
    }

    pub fn find_metadata_index(&mut self, meta_ptr: usize) -> i32 {
        if meta_ptr == 0 {
            return 0;
        }
        if let Some(pos) = self.metadata.iter().position(|&m| m == meta_ptr) {
            return (pos + 1) as i32;
        }
        self.allocate_metadata_index(meta_ptr)
    }

    pub fn oop_at(&self, index: i32) -> usize {
        if index <= 0 {
            0
        } else {
            self.oops.get((index - 1) as usize).copied().unwrap_or(0)
        }
    }

    pub fn metadata_at(&self, index: i32) -> usize {
        if index <= 0 {
            0
        } else {
            self.metadata.get((index - 1) as usize).copied().unwrap_or(0)
        }
    }

    pub fn oop_count(&self) -> usize {
        self.oops.len()
    }

    pub fn metadata_count(&self) -> usize {
        self.metadata.len()
    }

    pub fn freeze(&mut self) {
        self.frozen = true;
    }

    pub fn is_frozen(&self) -> bool {
        self.frozen
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oop_recorder_deduplicates_and_retrieves() {
        let mut rec = OopRecorder::new();
        assert_eq!(rec.find_index(0), 0);
        let i1 = rec.find_index(0x1000);
        let i2 = rec.find_index(0x2000);
        let i1_dup = rec.find_index(0x1000);
        assert_eq!(i1, 1);
        assert_eq!(i2, 2);
        assert_eq!(i1_dup, 1);
        assert_eq!(rec.oop_at(i2), 0x2000);
    }
}
