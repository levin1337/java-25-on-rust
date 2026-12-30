//! Port of OpenJDK 25 HotSpot `os_cpu/windows_x86/copy_windows_x86.hpp`.
//!
//! Element-wise atomic conjoint copy routines (handles overlapping forward and
//! backward copies safely without word tearing).

use super::atomic_windows_x86::Atomic;

/// Generic element-wise atomic conjoint copy helper.
///
/// Mirrors `pd_conjoint_atomic_helper<T>` in `copy_windows_x86.hpp`.
#[inline]
unsafe fn pd_conjoint_atomic_helper<T: std::marker::Copy>(
    from: *const T,
    to: *mut T,
    count: usize,
    load_fn: unsafe fn(*const T) -> T,
    store_fn: unsafe fn(*mut T, T),
) {
    if count == 0 || from as usize == to as usize {
        return;
    }
    if (from as usize) > (to as usize) {
        // Copy forwards
        for i in 0..count {
            unsafe {
                let v = load_fn(from.add(i));
                store_fn(to.add(i), v);
            }
        }
    } else {
        // Copy backwards
        for i in (0..count).rev() {
            unsafe {
                let v = load_fn(from.add(i));
                store_fn(to.add(i), v);
            }
        }
    }
}

/// Port of HotSpot `Copy` platform-dependent Windows x86_64 routines.
pub struct Copy;

impl Copy {
    #[inline]
    pub unsafe fn pd_conjoint_bytes_atomic(from: *const u8, to: *mut u8, count: usize) {
        unsafe {
            pd_conjoint_atomic_helper(from, to, count, Atomic::load_u8, Atomic::store_u8);
        }
    }

    #[inline]
    pub unsafe fn pd_conjoint_jshorts_atomic(from: *const i16, to: *mut i16, count: usize) {
        unsafe {
            pd_conjoint_atomic_helper(from, to, count, Atomic::load_i16, Atomic::store_i16);
        }
    }

    #[inline]
    pub unsafe fn pd_conjoint_jints_atomic(from: *const i32, to: *mut i32, count: usize) {
        unsafe {
            pd_conjoint_atomic_helper(from, to, count, Atomic::load_i32, Atomic::store_i32);
        }
    }

    #[inline]
    pub unsafe fn pd_conjoint_jlongs_atomic(from: *const i64, to: *mut i64, count: usize) {
        unsafe {
            pd_conjoint_atomic_helper(from, to, count, Atomic::load_i64, Atomic::store_i64);
        }
    }

    #[inline]
    pub unsafe fn pd_conjoint_oops_atomic(from: *const usize, to: *mut usize, count: usize) {
        unsafe {
            pd_conjoint_atomic_helper(from, to, count, Atomic::load_usize, Atomic::store_usize);
        }
    }

    #[inline]
    pub unsafe fn pd_arrayof_conjoint_bytes(from: *const u8, to: *mut u8, count: usize) {
        unsafe { Self::pd_conjoint_bytes_atomic(from, to, count) }
    }

    #[inline]
    pub unsafe fn pd_arrayof_conjoint_jshorts(from: *const u8, to: *mut u8, count: usize) {
        unsafe { Self::pd_conjoint_jshorts_atomic(from as *const i16, to as *mut i16, count) }
    }

    #[inline]
    pub unsafe fn pd_arrayof_conjoint_jints(from: *const u8, to: *mut u8, count: usize) {
        unsafe { Self::pd_conjoint_jints_atomic(from as *const i32, to as *mut i32, count) }
    }

    #[inline]
    pub unsafe fn pd_arrayof_conjoint_jlongs(from: *const u8, to: *mut u8, count: usize) {
        unsafe { Self::pd_conjoint_jlongs_atomic(from as *const i64, to as *mut i64, count) }
    }

    #[inline]
    pub unsafe fn pd_arrayof_conjoint_oops(from: *const u8, to: *mut u8, count: usize) {
        unsafe { Self::pd_conjoint_oops_atomic(from as *const usize, to as *mut usize, count) }
    }

    /// Disjoint word copy (64-bit HeapWords).
    #[inline]
    pub unsafe fn disjoint_words(from: *const usize, to: *mut usize, count: usize) {
        if count > 0 {
            unsafe { std::ptr::copy_nonoverlapping(from, to, count) };
        }
    }

    /// Conjoint word copy (overlapping safe).
    #[inline]
    pub unsafe fn conjoint_words(from: *const usize, to: *mut usize, count: usize) {
        if count > 0 {
            unsafe { std::ptr::copy(from, to, count) };
        }
    }

    /// Zero words.
    #[inline]
    pub unsafe fn zero_to_words(to: *mut usize, count: usize) {
        if count > 0 {
            unsafe { std::ptr::write_bytes(to, 0, count) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_conjoint_overlapping_copies() {
        // Overlapping shift right (from < to => backwards copy)
        let mut buf: [i32; 8] = [1, 2, 3, 4, 5, 0, 0, 0];
        unsafe {
            Copy::pd_conjoint_jints_atomic(buf.as_ptr(), buf.as_mut_ptr().add(2), 5);
        }
        assert_eq!(buf, [1, 2, 1, 2, 3, 4, 5, 0]);

        // Overlapping shift left (from > to => forwards copy)
        unsafe {
            Copy::pd_conjoint_jints_atomic(buf.as_ptr().add(2), buf.as_mut_ptr(), 5);
        }
        assert_eq!(buf, [1, 2, 3, 4, 5, 4, 5, 0]);

        // 64-bit atomic copy
        let src64: [i64; 4] = [10, 20, 30, 40];
        let mut dst64: [i64; 4] = [0; 4];
        unsafe {
            Copy::pd_conjoint_jlongs_atomic(src64.as_ptr(), dst64.as_mut_ptr(), 4);
        }
        assert_eq!(dst64, [10, 20, 30, 40]);

        // Byte copy
        let mut bytes: [u8; 6] = [1, 2, 3, 4, 5, 6];
        unsafe {
            Copy::pd_conjoint_bytes_atomic(bytes.as_ptr(), bytes.as_mut_ptr().add(1), 5);
        }
        assert_eq!(bytes, [1, 1, 2, 3, 4, 5]);
    }
}
