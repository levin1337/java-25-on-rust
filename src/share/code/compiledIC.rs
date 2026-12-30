/*
 * Port of OpenJDK 25 HotSpot CompiledIC / CompiledICData
 * (share/code/compiledIC.hpp / compiledIC.cpp)
 */

use std::sync::atomic::{AtomicUsize, Ordering};

/// Inline-cache transition state (`CompiledIC`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompiledICState {
    Clean,
    Monomorphic,
    Megamorphic,
}

/// Out-of-line data cell attached to a compiled inline cache (`CompiledICData` in HotSpot 25).
#[derive(Debug)]
pub struct CompiledICData {
    speculated_klass: AtomicUsize,
    speculated_method: AtomicUsize,
    is_itable: bool,
}

impl CompiledICData {
    pub fn new(klass: usize, method: usize, is_itable: bool) -> Self {
        Self {
            speculated_klass: AtomicUsize::new(klass),
            speculated_method: AtomicUsize::new(method),
            is_itable,
        }
    }

    pub fn speculated_klass(&self) -> usize {
        self.speculated_klass.load(Ordering::Acquire)
    }

    pub fn speculated_method(&self) -> usize {
        self.speculated_method.load(Ordering::Acquire)
    }

    pub fn is_itable(&self) -> bool {
        self.is_itable
    }

    pub fn set_speculated(&self, klass: usize, method: usize) {
        self.speculated_klass.store(klass, Ordering::Release);
        self.speculated_method.store(method, Ordering::Release);
    }
}

/// Port of HotSpot `CompiledIC`.
#[derive(Debug)]
pub struct CompiledIC {
    call_pc: usize,
    destination: usize,
    state: CompiledICState,
    data: Option<CompiledICData>,
}

impl CompiledIC {
    pub fn new(call_pc: usize, destination: usize) -> Self {
        Self {
            call_pc,
            destination,
            state: CompiledICState::Clean,
            data: None,
        }
    }

    pub fn call_pc(&self) -> usize {
        self.call_pc
    }

    pub fn destination(&self) -> usize {
        self.destination
    }

    pub fn state(&self) -> CompiledICState {
        self.state
    }

    pub fn is_clean(&self) -> bool {
        self.state == CompiledICState::Clean
    }

    pub fn is_monomorphic(&self) -> bool {
        self.state == CompiledICState::Monomorphic
    }

    pub fn is_megamorphic(&self) -> bool {
        self.state == CompiledICState::Megamorphic
    }

    pub fn set_to_clean(&mut self, resolve_stub_pc: usize) {
        self.destination = resolve_stub_pc;
        self.state = CompiledICState::Clean;
        self.data = None;
    }

    pub fn set_to_monomorphic(&mut self, entry_pc: usize, klass: usize, method: usize) {
        self.destination = entry_pc;
        self.state = CompiledICState::Monomorphic;
        self.data = Some(CompiledICData::new(klass, method, false));
    }

    pub fn set_to_megamorphic(&mut self, vtable_stub_pc: usize, is_itable: bool) {
        self.destination = vtable_stub_pc;
        self.state = CompiledICState::Megamorphic;
        self.data = Some(CompiledICData::new(0, 0, is_itable));
    }

    pub fn ic_data(&self) -> Option<&CompiledICData> {
        self.data.as_ref()
    }
}
