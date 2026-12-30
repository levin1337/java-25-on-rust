/*
 * Port of OpenJDK 25 HotSpot StubQueue / StubInterface
 * (share/code/stubs.hpp / stubs.cpp)
 */

/// Entry metadata for a generated stub inside a `StubQueue`.
#[derive(Clone, Debug)]
pub struct StubEntry {
    pub name: String,
    pub offset: usize,
    pub size: usize,
}

/// Port of HotSpot `StubQueue` (ring/linear buffer of generated interpreter/runtime codelets).
#[derive(Clone, Debug)]
pub struct StubQueue {
    name: String,
    code: Vec<u8>,
    entries: Vec<StubEntry>,
    capacity: usize,
}

impl StubQueue {
    pub fn new(name: impl Into<String>, capacity: usize) -> Self {
        Self {
            name: name.into(),
            code: Vec::with_capacity(capacity),
            entries: Vec::new(),
            capacity,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn number_of_stubs(&self) -> usize {
        self.entries.len()
    }

    pub fn used_space(&self) -> usize {
        self.code.len()
    }

    pub fn available_space(&self) -> usize {
        self.capacity.saturating_sub(self.code.len())
    }

    pub fn push_stub(&mut self, name: impl Into<String>, bytes: &[u8]) -> Option<usize> {
        if bytes.len() > self.available_space() {
            return None;
        }
        let offset = self.code.len();
        self.code.extend_from_slice(bytes);
        self.entries.push(StubEntry {
            name: name.into(),
            offset,
            size: bytes.len(),
        });
        Some(offset)
    }

    pub fn stub_containing(&self, offset: usize) -> Option<&StubEntry> {
        self.entries
            .iter()
            .find(|e| offset >= e.offset && offset < e.offset + e.size)
    }

    pub fn entries(&self) -> &[StubEntry] {
        &self.entries
    }
}
