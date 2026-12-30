/*
 * Port of OpenJDK 25 HotSpot opto/c2_CodeStubs
 * (share/opto/c2_CodeStubs.hpp / c2_CodeStubs.cpp)
 */

/// Out-of-line C2 slow-path code stub (`C2CodeStub`).
#[derive(Clone, Debug)]
pub struct C2CodeStub {
    pub name: String,
    pub code: Vec<u8>,
}

/// Container of C2 out-of-line stubs emitted after main method body (`C2CodeStubList`).
#[derive(Clone, Debug, Default)]
pub struct C2CodeStubList {
    pub stubs: Vec<C2CodeStub>,
}

impl C2CodeStubList {
    pub fn add_stub(&mut self, name: impl Into<String>, code: Vec<u8>) {
        self.stubs.push(C2CodeStub {
            name: name.into(),
            code,
        });
    }
}
