/*
 * Port of OpenJDK 25 HotSpot MetadataFactory
 * (share/memory/metadataFactory.hpp)
 *
 * Typed factory for allocating and deallocating metadata arrays and objects
 * inside a `ClassLoaderMetaspace`.
 */

use crate::share::memory::allocation::{BYTES_PER_WORD, MetaWord};
use crate::share::memory::classLoaderMetaspace::ClassLoaderMetaspace;
use crate::share::memory::metaspaceUtils::MetadataType;

/// Typed metadata array allocated in Metaspace (mirrors HotSpot `Array<T>` header + payload).
#[repr(C)]
pub struct MetadataArray<T> {
    length: usize,
    data: *mut T,
    word_size: usize,
}

impl<T> MetadataArray<T> {
    #[inline]
    pub const fn length(&self) -> usize {
        self.length
    }

    #[inline]
    pub const fn is_empty(&self) -> bool {
        self.length == 0
    }

    #[inline]
    pub const fn data(&self) -> *mut T {
        self.data
    }

    #[inline]
    pub const fn word_size(&self) -> usize {
        self.word_size
    }

    /// # Safety
    /// The backing Metaspace allocation must still be live and initialized.
    pub unsafe fn as_slice(&self) -> &[T] {
        if self.length == 0 || self.data.is_null() {
            &[]
        } else {
            unsafe { std::slice::from_raw_parts(self.data, self.length) }
        }
    }

    /// # Safety
    /// The backing Metaspace allocation must still be live and exclusively accessed.
    pub unsafe fn as_mut_slice(&mut self) -> &mut [T] {
        if self.length == 0 || self.data.is_null() {
            &mut []
        } else {
            unsafe { std::slice::from_raw_parts_mut(self.data, self.length) }
        }
    }
}

/// Factory for creating and freeing metadata objects/arrays in Metaspace
/// (HotSpot `MetadataFactory`).
pub struct MetadataFactory;

impl MetadataFactory {
    /// Allocates a `MetadataArray<T>` of `length` elements initialized to `T::default()`.
    pub fn new_array<T: Default>(
        clm: &ClassLoaderMetaspace,
        length: usize,
    ) -> Option<MetadataArray<T>> {
        if length == 0 {
            return Some(MetadataArray {
                length: 0,
                data: std::ptr::null_mut(),
                word_size: 0,
            });
        }
        let byte_size = length.checked_mul(std::mem::size_of::<T>())?;
        let word_size = byte_size.div_ceil(BYTES_PER_WORD).max(1);
        let raw = clm.allocate(word_size, MetadataType::NonClassType);
        if raw.is_null() {
            return None;
        }
        let data = raw as *mut T;
        unsafe {
            for i in 0..length {
                data.add(i).write(T::default());
            }
        }
        Some(MetadataArray {
            length,
            data,
            word_size,
        })
    }

    /// Frees a `MetadataArray<T>` back to its owning `ClassLoaderMetaspace`.
    ///
    /// # Safety
    /// `array` must have been allocated from `clm` and no references to its elements may remain.
    pub unsafe fn free_array<T>(clm: &ClassLoaderMetaspace, array: MetadataArray<T>) {
        if array.data.is_null() || array.word_size == 0 {
            return;
        }
        unsafe {
            for i in 0..array.length {
                std::ptr::drop_in_place(array.data.add(i));
            }
            clm.deallocate(array.data as *mut MetaWord, array.word_size, false);
        }
    }

    /// Frees a single metadata object back to `clm`.
    ///
    /// # Safety
    /// `md` must have been allocated from `clm` as `T`.
    pub unsafe fn free_metadata<T>(clm: &ClassLoaderMetaspace, md: *mut T, is_class: bool) {
        if md.is_null() {
            return;
        }
        let word_size = std::mem::size_of::<T>().div_ceil(BYTES_PER_WORD).max(1);
        unsafe {
            std::ptr::drop_in_place(md);
            clm.deallocate(md as *mut MetaWord, word_size, is_class);
        }
    }
}
