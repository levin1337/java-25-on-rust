/*
 * Port of OpenJDK 25 HotSpot SymbolHandle / TempNewSymbol (share/oops/symbolHandle.hpp)
 *
 * RAII handle wrappers around `Symbol` with reference counting and a fixed-size
 * ring-buffer cleanup delayer (`TempSymbolCleanupDelayer`) matching HotSpot 25.
 */

use super::symbol::Symbol;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::ops::Deref;
use std::sync::Mutex;

/// Ring buffer delaying cleanup of temporary symbols (`TempSymbolCleanupDelayer`).
pub struct TempSymbolCleanupDelayer {
    queue: Mutex<Vec<Option<Symbol>>>,
    index: Mutex<usize>,
}

impl TempSymbolCleanupDelayer {
    pub const QUEUE_SIZE: usize = 128;

    pub fn new() -> Self {
        Self {
            queue: Mutex::new(vec![None; Self::QUEUE_SIZE]),
            index: Mutex::new(0),
        }
    }

    pub fn delay_cleanup(&self, s: Symbol) {
        let mut idx = self.index.lock().unwrap();
        let slot = *idx % Self::QUEUE_SIZE;
        *idx = idx.wrapping_add(1);
        let mut q = self.queue.lock().unwrap();
        q[slot] = Some(s);
    }

    pub fn drain_queue(&self) {
        let mut q = self.queue.lock().unwrap();
        for slot in q.iter_mut() {
            *slot = None;
        }
    }
}

impl Default for TempSymbolCleanupDelayer {
    fn default() -> Self {
        Self::new()
    }
}

/// Generic handle base (`SymbolHandleBase<TEMP>`).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SymbolHandleBase<const TEMP: bool> {
    sym: Option<Symbol>,
}

impl<const TEMP: bool> Default for SymbolHandleBase<TEMP> {
    #[inline]
    fn default() -> Self {
        Self { sym: None }
    }
}

impl<const TEMP: bool> SymbolHandleBase<TEMP> {
    #[inline]
    pub const fn empty() -> Self {
        Self { sym: None }
    }

    #[inline]
    pub fn new(sym: Symbol) -> Self {
        Self { sym: Some(sym) }
    }

    #[inline]
    pub fn is_null(&self) -> bool {
        self.sym.is_none()
    }

    #[inline]
    pub fn as_symbol(&self) -> Option<&Symbol> {
        self.sym.as_ref()
    }

    #[inline]
    pub fn into_symbol(self) -> Option<Symbol> {
        self.sym
    }

    pub fn compute_hash(&self) -> u32 {
        let mut hasher = DefaultHasher::new();
        if let Some(s) = &self.sym {
            s.as_bytes().hash(&mut hasher);
        }
        hasher.finish() as u32
    }
}

impl<const TEMP: bool> From<Symbol> for SymbolHandleBase<TEMP> {
    #[inline]
    fn from(sym: Symbol) -> Self {
        Self::new(sym)
    }
}

impl<const TEMP: bool> Deref for SymbolHandleBase<TEMP> {
    type Target = Option<Symbol>;

    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.sym
    }
}

/// Temporary holder for a newly created symbol (`TempNewSymbol`).
pub type TempNewSymbol = SymbolHandleBase<true>;

/// Semi-permanent handle holding a symbol (`SymbolHandle`).
pub type SymbolHandle = SymbolHandleBase<false>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn symbol_handle_and_delayer() {
        let s = Symbol::from("java/lang/Object");
        let h = SymbolHandle::new(s.clone());
        let t = TempNewSymbol::new(s.clone());
        assert_eq!(h.as_symbol().unwrap().as_str(), "java/lang/Object");
        assert_eq!(h.compute_hash(), t.compute_hash());

        let delayer = TempSymbolCleanupDelayer::new();
        delayer.delay_cleanup(s);
        delayer.drain_queue();
    }
}
