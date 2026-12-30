/*
 * Port of OpenJDK 25 HotSpot StubCodeGenerator
 * (share/runtime/stubCodeGenerator.hpp / stubCodeGenerator.cpp)
 *
 * Tracks generated stub code descriptors (`StubCodeDesc`), provides RAII
 * stub boundary marking (`StubCodeMark`), and supports PC-to-stub lookup for
 * stack traces, profilers, and crash reports.
 */

use std::sync::{Mutex, OnceLock};

/// Descriptor of one generated runtime stub (`StubCodeDesc`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StubCodeDesc {
    pub index: usize,
    pub group: String,
    pub name: String,
    pub begin: usize,
    pub end: usize,
}

impl StubCodeDesc {
    pub fn new(index: usize, group: &str, name: &str, begin: usize, end: usize) -> Self {
        Self {
            index,
            group: group.to_string(),
            name: name.to_string(),
            begin,
            end,
        }
    }

    #[inline]
    pub fn size_in_bytes(&self) -> usize {
        self.end.saturating_sub(self.begin)
    }

    #[inline]
    pub fn contains(&self, pc: usize) -> bool {
        pc >= self.begin && pc < self.end
    }

    /// Registers a `StubCodeDesc` in the global HotSpot stub descriptor list.
    pub fn register(group: &str, name: &str, begin: usize, end: usize) -> StubCodeDesc {
        let mut list = stub_desc_list().lock().unwrap();
        let index = list.len();
        let desc = StubCodeDesc::new(index, group, name, begin, end);
        list.push(desc.clone());
        desc
    }

    /// Looks up the stub descriptor containing `pc` (`StubCodeDesc::desc_for`).
    pub fn desc_for(pc: usize) -> Option<StubCodeDesc> {
        let list = stub_desc_list().lock().unwrap();
        list.iter().find(|d| d.contains(pc)).cloned()
    }

    /// Returns the name of the stub containing `pc`, if any (`StubCodeDesc::name_for`).
    pub fn name_for(pc: usize) -> Option<String> {
        Self::desc_for(pc).map(|d| d.name)
    }

    /// Looks up a stub descriptor by group and name.
    pub fn find_by_name(group: &str, name: &str) -> Option<StubCodeDesc> {
        let list = stub_desc_list().lock().unwrap();
        list.iter()
            .find(|d| d.group == group && d.name == name)
            .cloned()
    }

    pub fn count() -> usize {
        stub_desc_list().lock().unwrap().len()
    }
}

fn stub_desc_list() -> &'static Mutex<Vec<StubCodeDesc>> {
    static LIST: OnceLock<Mutex<Vec<StubCodeDesc>>> = OnceLock::new();
    LIST.get_or_init(|| Mutex::new(Vec::new()))
}

/// Base stub code generator (`StubCodeGenerator`).
#[derive(Debug, Default)]
pub struct StubCodeGenerator {
    code_buffer: Vec<u8>,
    base_address: usize,
    print_code: bool,
}

impl StubCodeGenerator {
    pub fn new(base_address: usize, print_code: bool) -> Self {
        Self {
            code_buffer: Vec::new(),
            base_address,
            print_code,
        }
    }

    #[inline]
    pub fn pc(&self) -> usize {
        self.base_address + self.code_buffer.len()
    }

    #[inline]
    pub fn emit_bytes(&mut self, bytes: &[u8]) {
        self.code_buffer.extend_from_slice(bytes);
    }

    #[inline]
    pub fn code(&self) -> &[u8] {
        &self.code_buffer
    }

    #[inline]
    pub fn print_code(&self) -> bool {
        self.print_code
    }

    /// Emits a stub with `StubCodeMark` prologue/epilogue registration.
    pub fn generate_stub<F: FnOnce(&mut Self)>(&mut self, group: &str, name: &str, emit: F) -> StubCodeDesc {
        let begin = self.pc();
        emit(self);
        let end = self.pc();
        StubCodeDesc::register(group, name, begin, end)
    }
}

/// RAII marker recording a stub's `[begin, end)` range on drop (`StubCodeMark`).
pub struct StubCodeMark<'a> {
    generator: &'a mut StubCodeGenerator,
    group: String,
    name: String,
    begin: usize,
}

impl<'a> StubCodeMark<'a> {
    pub fn new(generator: &'a mut StubCodeGenerator, group: &str, name: &str) -> Self {
        let begin = generator.pc();
        Self {
            generator,
            group: group.to_string(),
            name: name.to_string(),
            begin,
        }
    }

    pub fn generator(&mut self) -> &mut StubCodeGenerator {
        self.generator
    }
}

impl Drop for StubCodeMark<'_> {
    fn drop(&mut self) {
        let end = self.generator.pc();
        StubCodeDesc::register(&self.group, &self.name, self.begin, end);
    }
}
