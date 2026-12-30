/*
 * Port of OpenJDK 25 HotSpot c1_CodeStubs
 * (share/c1/c1_CodeStubs.hpp / c1_CodeStubs_x86.cpp)
 */

/// Out-of-line slow-path stub emitted at the end of a C1 nmethod (`CodeStub`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CodeStub {
    RangeCheck { bci: i32, throw_index_out_of_bounds: bool },
    DivByZero { bci: i32 },
    Deoptimize { bci: i32, action: i32, reason: i32 },
    NewInstance { klass_index: u16, bci: i32 },
    NewTypeArray { elem_type: u8, bci: i32 },
    NewObjectArray { klass_index: u16, bci: i32 },
    MonitorEnter { bci: i32 },
    MonitorExit { bci: i32 },
    SimpleException { bci: i32, stub_id: u32 },
    Patching { patch_id: u32, bci: i32 },
    PredicateFailed { bci: i32 },
}

/// List of deferred `CodeStub`s collected during C1 LIR generation (`CodeStubList`).
#[derive(Clone, Debug, Default)]
pub struct CodeStubList {
    stubs: Vec<CodeStub>,
}

impl CodeStubList {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn append(&mut self, stub: CodeStub) -> usize {
        let id = self.stubs.len();
        self.stubs.push(stub);
        id
    }

    pub fn stubs(&self) -> &[CodeStub] {
        &self.stubs
    }

    pub fn len(&self) -> usize {
        self.stubs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.stubs.is_empty()
    }
}
