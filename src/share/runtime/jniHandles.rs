/*
 * Port of OpenJDK 25 HotSpot JNIHandles (share/runtime/jniHandles.hpp / jniHandles.cpp)
 *
 * Implements JNI local, global, and weak-global object handles:
 *   - Low-bit pointer/index tagging (`LOCAL_TAG = 0`, `GLOBAL_TAG = 1`, `WEAK_GLOBAL_TAG = 2`),
 *   - Per-thread linked `JNIHandleBlock` chunks for fast local handle allocation,
 *   - Global and weak-global `OopStorage` tables with free-list recycling and
 *     weak-reference clearing,
 *   - `JNIHandles` resolution, creation, destruction, and identity comparison.
 */

use crate::share::oops::oop::Oop;
use std::sync::{Mutex, OnceLock};

/// Tag bit constants for distinguishing JNI handle storage kind.
pub const LOCAL_TAG: usize = 0;
pub const GLOBAL_TAG: usize = 1;
pub const WEAK_GLOBAL_TAG: usize = 2;
pub const TAG_SIZE: usize = 2;
pub const TAG_MASK: usize = (1usize << TAG_SIZE) - 1;

/// JNI handle type tag (`JNIHandles::TypeTag`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum TypeTag {
    Local = LOCAL_TAG,
    Global = GLOBAL_TAG,
    WeakGlobal = WEAK_GLOBAL_TAG,
}

/// Opaque JNI object handle (`jobject` / `jweak`) carrying a 2-bit storage tag
/// in its low bits and a slot identifier in its upper bits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct JniHandle(pub usize);

impl JniHandle {
    pub const NULL: Self = Self(0);

    #[inline]
    pub const fn new(slot_id: usize, tag: TypeTag) -> Self {
        // Reserve 0 for NULL by adding 1 to slot_id before shifting.
        Self(((slot_id + 1) << TAG_SIZE) | (tag as usize))
    }

    #[inline]
    pub const fn is_null(self) -> bool {
        self.0 == 0
    }

    #[inline]
    pub const fn tag_bits(self) -> usize {
        self.0 & TAG_MASK
    }

    #[inline]
    pub const fn slot_id(self) -> Option<usize> {
        if self.0 == 0 {
            None
        } else {
            Some((self.0 >> TAG_SIZE) - 1)
        }
    }

    #[inline]
    pub const fn is_local(self) -> bool {
        !self.is_null() && self.tag_bits() == LOCAL_TAG
    }

    #[inline]
    pub const fn is_global(self) -> bool {
        !self.is_null() && self.tag_bits() == GLOBAL_TAG
    }

    #[inline]
    pub const fn is_weak_global(self) -> bool {
        !self.is_null() && self.tag_bits() == WEAK_GLOBAL_TAG
    }
}

/// HotSpot `OopStorage` backing global and weak-global JNI handles.
#[derive(Debug, Default)]
pub struct OopStorage {
    name: &'static str,
    slots: Vec<Option<Oop>>,
    free_list: Vec<usize>,
}

impl OopStorage {
    pub fn new(name: &'static str) -> Self {
        Self {
            name,
            slots: Vec::new(),
            free_list: Vec::new(),
        }
    }

    #[inline]
    pub fn name(&self) -> &'static str {
        self.name
    }

    /// Allocates a slot storing `obj` and returns its slot index.
    pub fn allocate(&mut self, obj: Oop) -> usize {
        if let Some(idx) = self.free_list.pop() {
            self.slots[idx] = Some(obj);
            idx
        } else {
            let idx = self.slots.len();
            self.slots.push(Some(obj));
            idx
        }
    }

    /// Resolves a slot index to its stored `Oop`, or `Oop::Null` if cleared/invalid.
    pub fn resolve(&self, idx: usize) -> Oop {
        self.slots
            .get(idx)
            .and_then(|s| *s)
            .unwrap_or(Oop::Null)
    }

    /// Clears a slot's referent (used by GC for weak globals) without releasing the slot.
    pub fn clear_slot(&mut self, idx: usize) {
        if let Some(slot) = self.slots.get_mut(idx) {
            *slot = Some(Oop::Null);
        }
    }

    /// Releases a slot back to the free list.
    pub fn release(&mut self, idx: usize) {
        if let Some(slot) = self.slots.get_mut(idx) {
            if slot.is_some() {
                *slot = None;
                self.free_list.push(idx);
            }
        }
    }

    /// Number of currently allocated handles.
    pub fn allocation_count(&self) -> usize {
        self.slots.len() - self.free_list.len()
    }

    /// Visits every live `Oop` in this storage (for GC root scanning).
    pub fn oops_do<F: FnMut(&mut Oop)>(&mut self, mut f: F) {
        for slot in &mut self.slots {
            if let Some(oop) = slot.as_mut() {
                f(oop);
            }
        }
    }
}

/// HotSpot `JNIHandleBlock` — fixed-size block of local JNI handles (`block_size_in_oops = 32`)
/// chained via `next` and pushed/popped across JNI local frames (`PushLocalFrame`/`PopLocalFrame`).
#[derive(Debug)]
pub struct JNIHandleBlock {
    pub handles: [Oop; Self::BLOCK_SIZE_IN_OOPS],
    pub top: usize,
    pub next: Option<Box<JNIHandleBlock>>,
    pub free_list_indices: Vec<usize>,
    /// Base slot id of this block in its owning thread's local handle space.
    pub base_slot: usize,
}

impl JNIHandleBlock {
    pub const BLOCK_SIZE_IN_OOPS: usize = 32;

    pub fn new(base_slot: usize) -> Self {
        Self {
            handles: [Oop::Null; Self::BLOCK_SIZE_IN_OOPS],
            top: 0,
            next: None,
            free_list_indices: Vec::new(),
            base_slot,
        }
    }

    /// Allocates a local JNI handle in this block chain.
    pub fn allocate_handle(&mut self, obj: Oop) -> JniHandle {
        if obj.is_null() {
            return JniHandle::NULL;
        }
        if let Some(idx) = self.free_list_indices.pop() {
            self.handles[idx] = obj;
            return JniHandle::new(self.base_slot + idx, TypeTag::Local);
        }
        if self.top < Self::BLOCK_SIZE_IN_OOPS {
            let idx = self.top;
            self.handles[idx] = obj;
            self.top += 1;
            return JniHandle::new(self.base_slot + idx, TypeTag::Local);
        }
        let next_base = self.base_slot + Self::BLOCK_SIZE_IN_OOPS;
        let next = self
            .next
            .get_or_insert_with(|| Box::new(JNIHandleBlock::new(next_base)));
        next.allocate_handle(obj)
    }

    /// Resolves a local handle within this block chain.
    pub fn resolve_local(&self, handle: JniHandle) -> Option<Oop> {
        if !handle.is_local() {
            return None;
        }
        let slot = handle.slot_id()?;
        if slot >= self.base_slot && slot < self.base_slot + Self::BLOCK_SIZE_IN_OOPS {
            let local_idx = slot - self.base_slot;
            if local_idx < self.top {
                return Some(self.handles[local_idx]);
            }
            return None;
        }
        self.next.as_deref()?.resolve_local(handle)
    }

    /// Destroys a local handle, marking its slot as cleared and reusable.
    pub fn destroy_local(&mut self, handle: JniHandle) -> bool {
        if !handle.is_local() {
            return false;
        }
        let Some(slot) = handle.slot_id() else {
            return false;
        };
        if slot >= self.base_slot && slot < self.base_slot + Self::BLOCK_SIZE_IN_OOPS {
            let local_idx = slot - self.base_slot;
            if local_idx < self.top {
                self.handles[local_idx] = Oop::Null;
                self.free_list_indices.push(local_idx);
                return true;
            }
            return false;
        }
        self.next
            .as_deref_mut()
            .map(|n| n.destroy_local(handle))
            .unwrap_or(false)
    }

    /// Clears all handles in this block and chained blocks (`clear`).
    pub fn clear(&mut self) {
        self.handles = [Oop::Null; Self::BLOCK_SIZE_IN_OOPS];
        self.top = 0;
        self.free_list_indices.clear();
        if let Some(next) = self.next.as_deref_mut() {
            next.clear();
        }
    }

    /// Visits all live local oops in this block chain (`oops_do`).
    pub fn oops_do<F: FnMut(&mut Oop)>(&mut self, f: &mut F) {
        for oop in &mut self.handles[..self.top] {
            if !oop.is_null() {
                f(oop);
            }
        }
        if let Some(next) = self.next.as_deref_mut() {
            next.oops_do(f);
        }
    }
}

fn global_storage() -> &'static Mutex<OopStorage> {
    static GLOBAL: OnceLock<Mutex<OopStorage>> = OnceLock::new();
    GLOBAL.get_or_init(|| Mutex::new(OopStorage::new("JNI global")))
}

fn weak_global_storage() -> &'static Mutex<OopStorage> {
    static WEAK: OnceLock<Mutex<OopStorage>> = OnceLock::new();
    WEAK.get_or_init(|| Mutex::new(OopStorage::new("JNI weak")))
}

/// HotSpot `JNIHandles` static facade for creating, resolving, and destroying
/// local, global, and weak-global JNI handles.
pub struct JNIHandles;

impl JNIHandles {
    pub const LOCAL_TAG: usize = LOCAL_TAG;
    pub const GLOBAL_TAG: usize = GLOBAL_TAG;
    pub const WEAK_GLOBAL_TAG: usize = WEAK_GLOBAL_TAG;

    /// Creates a local JNI handle in `block`.
    pub fn make_local(block: &mut JNIHandleBlock, obj: Oop) -> JniHandle {
        block.allocate_handle(obj)
    }

    /// Destroys a local JNI handle in `block`.
    pub fn destroy_local(block: &mut JNIHandleBlock, handle: JniHandle) {
        let _ = block.destroy_local(handle);
    }

    /// Creates a strong global JNI handle.
    pub fn make_global(obj: Oop) -> JniHandle {
        if obj.is_null() {
            return JniHandle::NULL;
        }
        let mut storage = global_storage().lock().unwrap();
        let slot = storage.allocate(obj);
        JniHandle::new(slot, TypeTag::Global)
    }

    /// Destroys a strong global JNI handle.
    pub fn destroy_global(handle: JniHandle) {
        if handle.is_global() {
            if let Some(slot) = handle.slot_id() {
                let mut storage = global_storage().lock().unwrap();
                storage.release(slot);
            }
        }
    }

    /// Creates a weak global JNI handle (`jweak`).
    pub fn make_weak_global(obj: Oop) -> JniHandle {
        if obj.is_null() {
            return JniHandle::NULL;
        }
        let mut storage = weak_global_storage().lock().unwrap();
        let slot = storage.allocate(obj);
        JniHandle::new(slot, TypeTag::WeakGlobal)
    }

    /// Destroys a weak global JNI handle.
    pub fn destroy_weak_global(handle: JniHandle) {
        if handle.is_weak_global() {
            if let Some(slot) = handle.slot_id() {
                let mut storage = weak_global_storage().lock().unwrap();
                storage.release(slot);
            }
        }
    }

    /// Clears a weak global handle's referent (simulates GC weak-ref clearing).
    pub fn clear_weak_global(handle: JniHandle) {
        if handle.is_weak_global() {
            if let Some(slot) = handle.slot_id() {
                let mut storage = weak_global_storage().lock().unwrap();
                storage.clear_slot(slot);
            }
        }
    }

    /// Returns true if `handle` is a weak global whose referent has been cleared.
    pub fn is_weak_global_cleared(handle: JniHandle) -> bool {
        if !handle.is_weak_global() {
            return false;
        }
        Self::resolve_global_or_weak(handle).is_null()
    }

    /// Resolves a global or weak-global handle without needing a local block.
    pub fn resolve_global_or_weak(handle: JniHandle) -> Oop {
        let Some(slot) = handle.slot_id() else {
            return Oop::Null;
        };
        match handle.tag_bits() {
            GLOBAL_TAG => global_storage().lock().unwrap().resolve(slot),
            WEAK_GLOBAL_TAG => weak_global_storage().lock().unwrap().resolve(slot),
            _ => Oop::Null,
        }
    }

    /// Resolves any JNI handle (local, global, or weak global).
    pub fn resolve(local_block: Option<&JNIHandleBlock>, handle: JniHandle) -> Oop {
        if handle.is_null() {
            return Oop::Null;
        }
        match handle.tag_bits() {
            LOCAL_TAG => local_block
                .and_then(|b| b.resolve_local(handle))
                .unwrap_or(Oop::Null),
            GLOBAL_TAG | WEAK_GLOBAL_TAG => Self::resolve_global_or_weak(handle),
            _ => Oop::Null,
        }
    }

    /// `JNIHandles::is_same_object` — compares two handles by resolved referent identity.
    pub fn is_same_object(
        local_block: Option<&JNIHandleBlock>,
        h1: JniHandle,
        h2: JniHandle,
    ) -> bool {
        Self::resolve(local_block, h1) == Self::resolve(local_block, h2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_jni_handle_tags_and_local_blocks() {
        let mut block = JNIHandleBlock::new(0);
        let obj = Oop::Instance(0xCAFE_0000);
        let local = JNIHandles::make_local(&mut block, obj);
        assert!(local.is_local());
        assert_eq!(local.tag_bits(), LOCAL_TAG);
        assert_eq!(JNIHandles::resolve(Some(&block), local), obj);

        // Allocate > 32 local handles to verify block chaining
        let mut extra = Vec::new();
        for i in 1..=40usize {
            extra.push(JNIHandles::make_local(&mut block, Oop::Instance(0x1000 + i)));
        }
        assert_eq!(
            JNIHandles::resolve(Some(&block), extra[39]),
            Oop::Instance(0x1000 + 40)
        );

        JNIHandles::destroy_local(&mut block, local);
        assert_eq!(JNIHandles::resolve(Some(&block), local), Oop::Null);
    }

    #[test]
    fn test_jni_global_and_weak_global_handles() {
        let obj = Oop::ObjArray(0xBEEF_1234);
        let g = JNIHandles::make_global(obj);
        let w = JNIHandles::make_weak_global(obj);

        assert!(g.is_global());
        assert_eq!(g.tag_bits(), GLOBAL_TAG);
        assert!(w.is_weak_global());
        assert_eq!(w.tag_bits(), WEAK_GLOBAL_TAG);
        assert!(JNIHandles::is_same_object(None, g, w));

        JNIHandles::clear_weak_global(w);
        assert!(JNIHandles::is_weak_global_cleared(w));
        assert_eq!(JNIHandles::resolve(None, w), Oop::Null);
        assert_eq!(JNIHandles::resolve(None, g), obj);

        JNIHandles::destroy_global(g);
        JNIHandles::destroy_weak_global(w);
    }
}
