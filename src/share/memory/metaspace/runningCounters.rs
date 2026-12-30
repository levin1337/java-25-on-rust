/*
 * Port of OpenJDK 25 HotSpot metaspace::RunningCounters
 * (share/memory/metaspace/runningCounters.hpp / runningCounters.cpp)
 *
 * Global running atomic word counters for class and non-class Metaspace.
 */

use crate::share::memory::metaspace::counters::SizeAtomicCounter;

static RESERVED_CLASS: SizeAtomicCounter = SizeAtomicCounter::new();
static RESERVED_NONCLASS: SizeAtomicCounter = SizeAtomicCounter::new();
static COMMITTED_CLASS: SizeAtomicCounter = SizeAtomicCounter::new();
static COMMITTED_NONCLASS: SizeAtomicCounter = SizeAtomicCounter::new();
static USED_CLASS: SizeAtomicCounter = SizeAtomicCounter::new();
static USED_NONCLASS: SizeAtomicCounter = SizeAtomicCounter::new();

/// Process-wide running word counters for Elastic Metaspace (HotSpot `RunningCounters`).
pub struct RunningCounters;

impl RunningCounters {
    #[inline]
    pub fn reserved_words_class() -> usize {
        RESERVED_CLASS.get()
    }

    #[inline]
    pub fn reserved_words_nonclass() -> usize {
        RESERVED_NONCLASS.get()
    }

    #[inline]
    pub fn reserved_words() -> usize {
        RESERVED_CLASS.get() + RESERVED_NONCLASS.get()
    }

    #[inline]
    pub fn committed_words_class() -> usize {
        COMMITTED_CLASS.get()
    }

    #[inline]
    pub fn committed_words_nonclass() -> usize {
        COMMITTED_NONCLASS.get()
    }

    #[inline]
    pub fn committed_words() -> usize {
        COMMITTED_CLASS.get() + COMMITTED_NONCLASS.get()
    }

    #[inline]
    pub fn used_words_class() -> usize {
        USED_CLASS.get()
    }

    #[inline]
    pub fn used_words_nonclass() -> usize {
        USED_NONCLASS.get()
    }

    #[inline]
    pub fn used_words() -> usize {
        USED_CLASS.get() + USED_NONCLASS.get()
    }

    #[inline]
    pub fn inc_reserved(is_class: bool, words: usize) {
        if is_class {
            RESERVED_CLASS.increment_by(words);
        } else {
            RESERVED_NONCLASS.increment_by(words);
        }
    }

    #[inline]
    pub fn dec_reserved(is_class: bool, words: usize) {
        if is_class {
            RESERVED_CLASS.decrement_by(words);
        } else {
            RESERVED_NONCLASS.decrement_by(words);
        }
    }

    #[inline]
    pub fn inc_committed(is_class: bool, words: usize) {
        if is_class {
            COMMITTED_CLASS.increment_by(words);
        } else {
            COMMITTED_NONCLASS.increment_by(words);
        }
    }

    #[inline]
    pub fn dec_committed(is_class: bool, words: usize) {
        if is_class {
            COMMITTED_CLASS.decrement_by(words);
        } else {
            COMMITTED_NONCLASS.decrement_by(words);
        }
    }

    #[inline]
    pub fn inc_used(is_class: bool, words: usize) {
        if is_class {
            USED_CLASS.increment_by(words);
        } else {
            USED_NONCLASS.increment_by(words);
        }
    }

    #[inline]
    pub fn dec_used(is_class: bool, words: usize) {
        if is_class {
            USED_CLASS.decrement_by(words);
        } else {
            USED_NONCLASS.decrement_by(words);
        }
    }
}
