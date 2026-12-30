/*
 * Port of OpenJDK 25 HotSpot NativeCallStackStorage
 * (share/nmt/nmtNativeCallStackStorage.hpp / nmtNativeCallStackStorage.cpp)
 */

use std::collections::HashMap;

/// Deduplicated storage for NMT native call stacks (`NativeCallStackStorage`).
#[derive(Clone, Debug, Default)]
pub struct NativeCallStackStorage {
    stacks: Vec<Vec<usize>>,
    index: HashMap<Vec<usize>, usize>,
}

impl NativeCallStackStorage {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, stack: Vec<usize>) -> usize {
        if let Some(&id) = self.index.get(&stack) {
            return id;
        }
        let id = self.stacks.len();
        self.index.insert(stack.clone(), id);
        self.stacks.push(stack);
        id
    }

    pub fn get(&self, id: usize) -> Option<&[usize]> {
        self.stacks.get(id).map(|v| v.as_slice())
    }

    pub fn count(&self) -> usize {
        self.stacks.len()
    }
}
