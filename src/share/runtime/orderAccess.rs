/*
 * Port of OpenJDK 25 HotSpot OrderAccess (share/runtime/orderAccess.hpp)
 *
 * Memory ordering barriers matching HotSpot's OrderAccess API:
 *   loadload, storestore, loadstore, storeload, acquire, release, fence, cross_modify_fence.
 */

use std::sync::atomic::{Ordering, compiler_fence, fence};

pub struct OrderAccess;

impl OrderAccess {
    #[inline]
    pub fn loadload() {
        fence(Ordering::Acquire);
    }

    #[inline]
    pub fn storestore() {
        fence(Ordering::Release);
    }

    #[inline]
    pub fn loadstore() {
        fence(Ordering::AcqRel);
    }

    #[inline]
    pub fn storeload() {
        fence(Ordering::SeqCst);
    }

    #[inline]
    pub fn acquire() {
        fence(Ordering::Acquire);
    }

    #[inline]
    pub fn release() {
        fence(Ordering::Release);
    }

    #[inline]
    pub fn fence() {
        fence(Ordering::SeqCst);
    }

    /// Serializes instruction fetch with respect to cross-modifying code.
    #[inline]
    pub fn cross_modify_fence() {
        fence(Ordering::SeqCst);
    }

    /// Compiler-only barrier preventing instruction reordering across this point.
    #[inline]
    pub fn compiler_barrier() {
        compiler_fence(Ordering::SeqCst);
    }
}
