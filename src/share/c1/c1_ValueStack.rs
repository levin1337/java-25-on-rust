/*
 * Port of OpenJDK 25 HotSpot c1_ValueStack
 * (share/c1/c1_ValueStack.hpp / c1_ValueStack.cpp)
 */

use super::c1_ValueType::ValueType;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValueStackKind {
    Parsing,
    CallerState,
    StateBefore,
    StateAfter,
    ExceptionState,
    EmptyExceptionState,
    BlockBeginState,
}

/// Abstract JVM operand stack + local variable table + lock stack for C1 HIR (`ValueStack`).
#[derive(Clone, Debug)]
pub struct ValueStack {
    pub locals: Vec<Option<usize>>,
    pub stack: Vec<usize>,
    pub locks: Vec<usize>,
    pub bci: i32,
    pub kind: ValueStackKind,
    pub caller_state: Option<Box<ValueStack>>,
}

impl ValueStack {
    pub fn new(locals_size: usize, kind: ValueStackKind) -> Self {
        Self {
            locals: vec![None; locals_size],
            stack: Vec::new(),
            locks: Vec::new(),
            bci: -1,
            kind,
            caller_state: None,
        }
    }

    pub fn locals_size(&self) -> usize {
        self.locals.len()
    }

    pub fn stack_size(&self) -> usize {
        self.stack.len()
    }

    pub fn locks_size(&self) -> usize {
        self.locks.len()
    }

    pub fn load_local(&self, index: usize) -> Option<usize> {
        self.locals.get(index).copied().flatten()
    }

    pub fn store_local(&mut self, index: usize, value_id: usize, ty: ValueType) {
        if index < self.locals.len() {
            self.locals[index] = Some(value_id);
            if ty.size() == 2 && index + 1 < self.locals.len() {
                self.locals[index + 1] = None;
            }
        }
    }

    pub fn push(&mut self, value_id: usize, ty: ValueType) {
        self.stack.push(value_id);
        if ty.size() == 2 {
            self.stack.push(usize::MAX); // hi-word sentinel
        }
    }

    pub fn pop(&mut self, ty: ValueType) -> Option<usize> {
        if ty.size() == 2 {
            let _hi = self.stack.pop()?;
        }
        self.stack.pop()
    }

    pub fn lock(&mut self, obj_id: usize) -> usize {
        self.locks.push(obj_id);
        self.locks.len() - 1
    }

    pub fn unlock(&mut self) -> Option<usize> {
        self.locks.pop()
    }

    pub fn copy(&self, new_kind: ValueStackKind, bci: i32) -> Self {
        let mut c = self.clone();
        c.kind = new_kind;
        c.bci = bci;
        c
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn value_stack_push_pop_and_locals() {
        let mut vs = ValueStack::new(4, ValueStackKind::Parsing);
        vs.store_local(0, 10, ValueType::Int);
        vs.push(10, ValueType::Int);
        vs.push(20, ValueType::Long);
        assert_eq!(vs.stack_size(), 3);
        assert_eq!(vs.pop(ValueType::Long), Some(20));
        assert_eq!(vs.pop(ValueType::Int), Some(10));
        assert_eq!(vs.load_local(0), Some(10));
    }
}
