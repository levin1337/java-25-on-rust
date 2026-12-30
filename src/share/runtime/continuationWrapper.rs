/*
 * Port of OpenJDK 25 HotSpot ContinuationWrapper
 * (share/runtime/continuationWrapper.inline.hpp)
 *
 * Scoped runtime wrapper around a `jdk.internal.vm.Continuation` instance, its
 * active `ContinuationEntry` on the carrier stack, and its tail `StackChunkOop`.
 */

use super::continuationEntry::ContinuationEntry;
use crate::share::oops::oop::Oop;
use crate::share::oops::stackChunkOop::StackChunkOop;

/// HotSpot `ContinuationWrapper` — mediates access to a continuation's entry,
/// tail stack chunk, argsize, preempted flag, and completion state during
/// freeze and thaw.
#[derive(Debug, Clone)]
pub struct ContinuationWrapper {
    thread_id: u64,
    entry: Option<ContinuationEntry>,
    continuation: Oop,
    tail: Option<StackChunkOop>,
    done: bool,
    preempted: bool,
    argsize: usize,
}

impl ContinuationWrapper {
    pub fn new(
        thread_id: u64,
        continuation: Oop,
        entry: Option<ContinuationEntry>,
        tail: Option<StackChunkOop>,
    ) -> Self {
        let argsize = tail.as_ref().map(|c| c.argsize()).unwrap_or(0);
        let preempted = tail.as_ref().map(|c| c.is_preempted()).unwrap_or(false);
        Self {
            thread_id,
            entry,
            continuation,
            tail,
            done: false,
            preempted,
            argsize,
        }
    }

    #[inline]
    pub fn thread_id(&self) -> u64 {
        self.thread_id
    }

    #[inline]
    pub fn continuation(&self) -> Oop {
        self.continuation
    }

    #[inline]
    pub fn entry(&self) -> Option<&ContinuationEntry> {
        self.entry.as_ref()
    }

    #[inline]
    pub fn entry_sp(&self) -> usize {
        self.entry.as_ref().map(|e| e.entry_sp()).unwrap_or(0)
    }

    #[inline]
    pub fn tail(&self) -> Option<&StackChunkOop> {
        self.tail.as_ref()
    }

    #[inline]
    pub fn tail_mut(&mut self) -> Option<&mut StackChunkOop> {
        self.tail.as_mut()
    }

    #[inline]
    pub fn set_tail(&mut self, chunk: Option<StackChunkOop>) {
        self.tail = chunk;
    }

    #[inline]
    pub fn take_tail(&mut self) -> Option<StackChunkOop> {
        self.tail.take()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.tail.as_ref().map(|c| c.is_empty()).unwrap_or(true)
    }

    #[inline]
    pub fn is_done(&self) -> bool {
        self.done
    }

    #[inline]
    pub fn set_done(&mut self, done: bool) {
        self.done = done;
    }

    #[inline]
    pub fn is_preempted(&self) -> bool {
        self.preempted
    }

    #[inline]
    pub fn set_preempted(&mut self, preempted: bool) {
        self.preempted = preempted;
    }

    #[inline]
    pub fn argsize(&self) -> usize {
        self.argsize
    }

    #[inline]
    pub fn set_argsize(&mut self, argsize: usize) {
        self.argsize = argsize;
    }

    /// Marks the continuation as cleanly completed (`done()`).
    pub fn finish(&mut self) {
        self.done = true;
        self.tail = None;
    }
}
