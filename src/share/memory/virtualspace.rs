/*
 * Port of OpenJDK 25 HotSpot VirtualSpace
 * (share/memory/virtualspace.hpp / virtualspace.cpp)
 *
 * Manages a reserved address space with explicit commit/uncommit granularity
 * (`low_boundary`..`high_boundary` reserved, `low`..`high` committed, with
 * lower/middle/upper large-page sub-region watermarks).
 */

use crate::share::memory::allocation::{align_up, is_aligned, pointer_delta_bytes, vm_page_size};
use crate::share::memory::reservedSpace::ReservedSpace;

/// Growable/shrinkable committed region within a `ReservedSpace` (HotSpot `VirtualSpace`).
#[derive(Debug)]
pub struct VirtualSpace {
    // Reserved boundaries
    low_boundary: *mut u8,
    high_boundary: *mut u8,

    // Committed region [low, high)
    low: *mut u8,
    high: *mut u8,

    // Large-page sub-regions (lower small pages, middle large pages, upper small pages)
    lower_high: *mut u8,
    middle_high: *mut u8,
    upper_high: *mut u8,

    lower_high_boundary: *mut u8,
    middle_high_boundary: *mut u8,
    upper_high_boundary: *mut u8,

    lower_alignment: usize,
    middle_alignment: usize,
    upper_alignment: usize,

    special: bool,
    executable: bool,
}

unsafe impl Send for VirtualSpace {}
unsafe impl Sync for VirtualSpace {}

impl Default for VirtualSpace {
    fn default() -> Self {
        Self::new()
    }
}

impl VirtualSpace {
    pub const fn new() -> Self {
        Self {
            low_boundary: std::ptr::null_mut(),
            high_boundary: std::ptr::null_mut(),
            low: std::ptr::null_mut(),
            high: std::ptr::null_mut(),
            lower_high: std::ptr::null_mut(),
            middle_high: std::ptr::null_mut(),
            upper_high: std::ptr::null_mut(),
            lower_high_boundary: std::ptr::null_mut(),
            middle_high_boundary: std::ptr::null_mut(),
            upper_high_boundary: std::ptr::null_mut(),
            lower_alignment: 0,
            middle_alignment: 0,
            upper_alignment: 0,
            special: false,
            executable: false,
        }
    }

    /// Initializes the `VirtualSpace` over `rs` with commit granularity `max_commit_granularity`.
    pub fn initialize_with_granularity(
        &mut self,
        rs: ReservedSpace,
        committed_size: usize,
        max_commit_granularity: usize,
    ) -> bool {
        if !rs.is_reserved() || committed_size > rs.size() {
            return false;
        }
        let page_size = if rs.page_size() == 0 {
            vm_page_size()
        } else {
            rs.page_size()
        };
        let granularity = max_commit_granularity.max(page_size);

        self.low_boundary = rs.base();
        self.high_boundary = rs.end();
        self.low = self.low_boundary;
        self.high = self.low_boundary;

        self.special = rs.special();
        self.executable = rs.executable();

        self.lower_alignment = page_size;
        self.middle_alignment = granularity.min(rs.size().max(page_size));
        self.upper_alignment = page_size;

        self.lower_high_boundary = self.low_boundary;
        self.middle_high_boundary = self.high_boundary;
        self.upper_high_boundary = self.high_boundary;

        self.lower_high = self.low_boundary;
        self.middle_high = self.low_boundary;
        self.upper_high = self.high_boundary;

        if committed_size > 0 {
            self.expand_by(committed_size, false)
        } else {
            true
        }
    }

    /// Initializes the `VirtualSpace` with default page granularity.
    pub fn initialize(&mut self, rs: ReservedSpace, committed_size: usize) -> bool {
        self.initialize_with_granularity(rs, committed_size, vm_page_size())
    }

    #[inline]
    pub const fn low(&self) -> *mut u8 {
        self.low
    }

    #[inline]
    pub const fn high(&self) -> *mut u8 {
        self.high
    }

    #[inline]
    pub const fn low_boundary(&self) -> *mut u8 {
        self.low_boundary
    }

    #[inline]
    pub const fn high_boundary(&self) -> *mut u8 {
        self.high_boundary
    }

    #[inline]
    pub const fn special(&self) -> bool {
        self.special
    }

    #[inline]
    pub const fn executable(&self) -> bool {
        self.executable
    }

    #[inline]
    pub fn committed_size(&self) -> usize {
        if self.low.is_null() {
            0
        } else {
            pointer_delta_bytes(self.high, self.low)
        }
    }

    #[inline]
    pub fn reserved_size(&self) -> usize {
        if self.low_boundary.is_null() {
            0
        } else {
            pointer_delta_bytes(self.high_boundary, self.low_boundary)
        }
    }

    #[inline]
    pub fn uncommitted_size(&self) -> usize {
        self.reserved_size().saturating_sub(self.committed_size())
    }

    #[inline]
    pub fn actual_committed_size(&self) -> usize {
        self.committed_size()
    }

    #[inline]
    pub fn contains(&self, p: *const u8) -> bool {
        let addr = p as usize;
        !self.low.is_null() && addr >= (self.low as usize) && addr < (self.high as usize)
    }

    /// Commits at least `bytes` additional space (rounded up to page alignment).
    pub fn expand_by(&mut self, bytes: usize, pre_touch: bool) -> bool {
        if bytes == 0 {
            return true;
        }
        let align = self.lower_alignment.max(vm_page_size());
        let aligned = align_up(bytes, align);
        if aligned > self.uncommitted_size() {
            return false;
        }
        let old_high = self.high;
        let new_high = old_high.wrapping_add(aligned);
        if !self.special && pre_touch && !old_high.is_null() {
            // Touch each page to fault in backing physical pages
            let mut cursor = old_high;
            while (cursor as usize) < (new_high as usize) {
                unsafe {
                    std::ptr::write_volatile(cursor, 0);
                }
                cursor = cursor.wrapping_add(align);
            }
        }
        self.high = new_high;
        self.middle_high = new_high;
        true
    }

    /// Uncommits `bytes` from the top of the committed range.
    pub fn shrink_by(&mut self, bytes: usize) {
        if bytes == 0 {
            return;
        }
        let align = self.lower_alignment.max(vm_page_size());
        assert!(is_aligned(bytes, align), "VirtualSpace::shrink_by: unaligned size");
        assert!(
            bytes <= self.committed_size(),
            "VirtualSpace::shrink_by: shrinking more than committed"
        );
        self.high = self.high.wrapping_sub(bytes);
        self.middle_high = self.high;
    }

    /// Releases tracking state (does not free the underlying `ReservedSpace`).
    pub fn release(&mut self) {
        *self = Self::new();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::share::memory::allocation::MemTag;

    #[test]
    fn virtual_space_expand_and_shrink() {
        let page = vm_page_size();
        let mut rs = ReservedSpace::reserve(page * 8, page, page, false, MemTag::mtTest);
        assert!(rs.is_reserved());

        let mut vs = VirtualSpace::new();
        assert!(vs.initialize(rs, page * 2));
        assert_eq!(vs.reserved_size(), page * 8);
        assert_eq!(vs.committed_size(), page * 2);
        assert_eq!(vs.uncommitted_size(), page * 6);
        assert!(vs.contains(vs.low()));
        assert!(!vs.contains(vs.high()));

        assert!(vs.expand_by(page * 3, true));
        assert_eq!(vs.committed_size(), page * 5);
        assert!(!vs.expand_by(page * 4, false));

        vs.shrink_by(page * 2);
        assert_eq!(vs.committed_size(), page * 3);

        vs.release();
        rs.release();
    }
}
