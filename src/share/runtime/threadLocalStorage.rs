/*
 * Port of OpenJDK 25 HotSpot ThreadLocalStorage
 * (share/runtime/threadLocalStorage.hpp)
 *
 * Fast thread-local storage for the current HotSpot `Thread*` handle.
 */

use std::cell::Cell;

thread_local! {
    static CURRENT_THREAD_PTR: Cell<usize> = const { Cell::new(0) };
}

pub struct ThreadLocalStorage;

impl ThreadLocalStorage {
    #[inline]
    pub fn thread() -> usize {
        CURRENT_THREAD_PTR.with(|c| c.get())
    }

    #[inline]
    pub fn set_thread(thread_ptr: usize) {
        CURRENT_THREAD_PTR.with(|c| c.set(thread_ptr));
    }

    #[inline]
    pub fn clear() {
        Self::set_thread(0);
    }
}
