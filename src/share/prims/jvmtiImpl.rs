/*
 * Port of OpenJDK 25 HotSpot JvmtiImpl (breakpoints, VM ops, frame-pop support)
 * (share/prims/jvmtiImpl.hpp / jvmtiImpl.cpp)
 */

/// Active JVMTI bytecode breakpoint (`JvmtiBreakpoint`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JvmtiBreakpoint {
    pub method_id: usize,
    pub bci: i32,
    pub orig_bytecode: u8,
}

/// Port of HotSpot `JvmtiBreakpoints` list.
#[derive(Clone, Debug, Default)]
pub struct JvmtiBreakpoints {
    breakpoints: Vec<JvmtiBreakpoint>,
}

impl JvmtiBreakpoints {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set(&mut self, bp: JvmtiBreakpoint) -> bool {
        if self.breakpoints.iter().any(|b| b.method_id == bp.method_id && b.bci == bp.bci) {
            return false;
        }
        self.breakpoints.push(bp);
        true
    }

    pub fn clear(&mut self, method_id: usize, bci: i32) -> bool {
        let before = self.breakpoints.len();
        self.breakpoints.retain(|b| !(b.method_id == method_id && b.bci == bci));
        self.breakpoints.len() < before
    }

    pub fn len(&self) -> usize {
        self.breakpoints.len()
    }

    pub fn is_empty(&self) -> bool {
        self.breakpoints.is_empty()
    }
}
