/*
 * Port of OpenJDK 25 HotSpot c1_LIRGenerator
 * (share/c1/c1_LIRGenerator.hpp / c1_LIRGenerator.cpp)
 */

use super::c1_CodeStubs::{CodeStub, CodeStubList};

/// HIR-to-LIR lowering driver (`LIRGenerator`).
#[derive(Clone, Debug, Default)]
pub struct LIRGenerator {
    next_vreg: i32,
    pub stubs: CodeStubList,
}

impl LIRGenerator {
    pub fn new() -> Self {
        Self {
            next_vreg: 100,
            stubs: CodeStubList::new(),
        }
    }

    pub fn new_register(&mut self) -> i32 {
        let r = self.next_vreg;
        self.next_vreg += 1;
        r
    }

    pub fn add_stub(&mut self, stub: CodeStub) -> usize {
        self.stubs.append(stub)
    }
}
