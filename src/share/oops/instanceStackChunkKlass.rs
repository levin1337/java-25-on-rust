/*
 * Port of OpenJDK 25 HotSpot InstanceStackChunkKlass
 * (share/oops/instanceStackChunkKlass.hpp, instanceStackChunkKlass.cpp)
 *
 * Specialized InstanceKlass descriptor for Project Loom `jdk.internal.vm.StackChunk`
 * objects, including stack payload offset and GC oop-bitmap sizing formulas.
 */

use super::klass::Klass;
use super::oopsHierarchy::KlassKind;
use super::stackChunkOop::StackChunkOop;
use super::symbol::Symbol;
use crate::share::utilities::accessFlags::AccessFlags;
use crate::share::utilities::globalDefinitions::{BITS_PER_WORD, BYTES_PER_WORD, align_up};
use std::sync::atomic::{AtomicUsize, Ordering};

static OFFSET_OF_STACK: AtomicUsize = AtomicUsize::new(0);

#[derive(Clone, Debug)]
pub struct InstanceStackChunkKlass {
    pub klass: Klass,
    /// Size of the fixed `StackChunk` header fields in bytes (before the variable stack payload).
    pub header_size_bytes: usize,
}

impl InstanceStackChunkKlass {
    pub const KIND: KlassKind = KlassKind::InstanceStackChunkKlassKind;

    pub fn new(header_size_bytes: usize) -> Self {
        let mut flags = AccessFlags::empty();
        flags.flags = AccessFlags::JVM_ACC_PUBLIC | AccessFlags::JVM_ACC_FINAL;
        Self {
            klass: Klass::new(Symbol::from("jdk/internal/vm/StackChunk"), flags),
            header_size_bytes,
        }
    }

    #[inline]
    pub const fn kind(&self) -> KlassKind {
        Self::KIND
    }

    pub fn init_offset_of_stack(offset_bytes: usize) {
        OFFSET_OF_STACK.store(offset_bytes, Ordering::Release);
    }

    #[inline]
    pub fn offset_of_stack() -> usize {
        OFFSET_OF_STACK.load(Ordering::Acquire)
    }

    /// Number of bits in the GC oop bitmap for a stack segment of `stack_size_in_words` words.
    /// With compressed oops (4 bytes/oop on 64-bit), there are 2 oop slots per word.
    #[inline]
    pub const fn bitmap_size_in_bits(stack_size_in_words: usize, compressed_oops: bool) -> usize {
        if compressed_oops {
            stack_size_in_words * 2
        } else {
            stack_size_in_words
        }
    }

    /// Size of the GC oop bitmap in heap words (`InstanceStackChunkKlass::bitmap_size`).
    #[inline]
    pub const fn bitmap_size(stack_size_in_words: usize, compressed_oops: bool) -> usize {
        let bits = Self::bitmap_size_in_bits(stack_size_in_words, compressed_oops);
        align_up(bits, BITS_PER_WORD) / BITS_PER_WORD
    }

    /// Total GC metadata size (bitmap words) for `stack_size_in_words`.
    #[inline]
    pub const fn gc_data_size(stack_size_in_words: usize, compressed_oops: bool) -> usize {
        Self::bitmap_size(stack_size_in_words, compressed_oops)
    }

    /// Total heap object size in words for a `StackChunk` with `stack_size_in_words`.
    pub fn instance_size_in_words(
        &self,
        stack_size_in_words: usize,
        compressed_oops: bool,
    ) -> usize {
        let header_words = align_up(
            Self::offset_of_stack().max(self.header_size_bytes),
            BYTES_PER_WORD,
        ) / BYTES_PER_WORD;
        header_words + stack_size_in_words + Self::gc_data_size(stack_size_in_words, compressed_oops)
    }

    /// Size in words of an existing `StackChunkOop`.
    pub fn oop_size_in_words(&self, chunk: &StackChunkOop, compressed_oops: bool) -> usize {
        self.instance_size_in_words(chunk.size(), compressed_oops)
    }

    #[inline]
    pub const fn internal_name(&self) -> &'static str {
        "{instance stack chunk class}"
    }
}
