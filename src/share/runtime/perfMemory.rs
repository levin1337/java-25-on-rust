/*
 * Port of OpenJDK 25 HotSpot PerfMemory (share/runtime/perfMemory.hpp / perfMemory.cpp)
 *
 * Implements the hsperfdata shared-memory binary layout:
 *   - `PerfDataPrologue` (`magic = 0xcafec0c0`, major=2, minor=0, byte_order,
 *     accessible, used, overflow, mod_time_stamp, entry_offset, num_entries),
 *   - `PerfDataEntry` fixed header + aligned variable-length name & data payload,
 *   - `PerfMemory` region allocator managing an in-memory hsperfdata buffer.
 */

use std::sync::{Mutex, OnceLock};

pub const PERFDATA_MAGIC: u32 = 0xCAFE_C0C0;
pub const PERFDATA_MAJOR_VERSION: i8 = 2;
pub const PERFDATA_MINOR_VERSION: i8 = 0;
pub const PERFDATA_BIG_ENDIAN: i8 = 0;
pub const PERFDATA_LITTLE_ENDIAN: i8 = 1;
pub const PERFDATA_NAME: &str = "hsperfdata";
pub const DEFAULT_PERF_MEMORY_SIZE: usize = 32 * 1024;

/// Binary prologue of an hsperfdata memory region (`PerfDataPrologue`, 32 bytes).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct PerfDataPrologue {
    pub magic: u32,
    pub byte_order: i8,
    pub major_version: i8,
    pub minor_version: i8,
    pub accessible: i8,
    pub used: i32,
    pub overflow: i32,
    pub mod_time_stamp: i64,
    pub entry_offset: i32,
    pub num_entries: i32,
}

impl PerfDataPrologue {
    pub const SIZE: usize = core::mem::size_of::<Self>();

    pub fn new() -> Self {
        let byte_order = if cfg!(target_endian = "little") {
            PERFDATA_LITTLE_ENDIAN
        } else {
            PERFDATA_BIG_ENDIAN
        };
        Self {
            magic: PERFDATA_MAGIC,
            byte_order,
            major_version: PERFDATA_MAJOR_VERSION,
            minor_version: PERFDATA_MINOR_VERSION,
            accessible: 0,
            used: Self::SIZE as i32,
            overflow: 0,
            mod_time_stamp: 0,
            entry_offset: Self::SIZE as i32,
            num_entries: 0,
        }
    }

    pub fn is_valid(&self) -> bool {
        self.magic == PERFDATA_MAGIC
            && self.major_version == PERFDATA_MAJOR_VERSION
            && self.minor_version == PERFDATA_MINOR_VERSION
    }
}

impl Default for PerfDataPrologue {
    fn default() -> Self {
        Self::new()
    }
}

/// Fixed header of one entry in the hsperfdata buffer (`PerfDataEntry`, 20 bytes).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct PerfDataEntry {
    pub entry_length: i32,
    pub name_offset: i32,
    pub vector_length: i32,
    pub data_type: u8,
    pub flags: u8,
    pub data_units: u8,
    pub data_variability: u8,
    pub data_offset: i32,
}

impl PerfDataEntry {
    pub const SIZE: usize = core::mem::size_of::<Self>();
}

/// In-memory hsperfdata region manager (`PerfMemory`).
#[derive(Debug)]
pub struct PerfMemoryRegion {
    prologue: PerfDataPrologue,
    buffer: Vec<u8>,
    top: usize,
    capacity: usize,
    initialized: bool,
}

impl PerfMemoryRegion {
    pub fn new(capacity: usize) -> Self {
        let cap = capacity.max(PerfDataPrologue::SIZE);
        let mut prologue = PerfDataPrologue::new();
        prologue.accessible = 1;
        let mut buffer = vec![0u8; cap];
        Self::write_prologue_to_buf(&prologue, &mut buffer);
        Self {
            prologue,
            buffer,
            top: PerfDataPrologue::SIZE,
            capacity: cap,
            initialized: true,
        }
    }

    fn write_prologue_to_buf(prologue: &PerfDataPrologue, buf: &mut [u8]) {
        if buf.len() < PerfDataPrologue::SIZE {
            return;
        }
        buf[0..4].copy_from_slice(&prologue.magic.to_ne_bytes());
        buf[4] = prologue.byte_order as u8;
        buf[5] = prologue.major_version as u8;
        buf[6] = prologue.minor_version as u8;
        buf[7] = prologue.accessible as u8;
        buf[8..12].copy_from_slice(&prologue.used.to_ne_bytes());
        buf[12..16].copy_from_slice(&prologue.overflow.to_ne_bytes());
        buf[16..24].copy_from_slice(&prologue.mod_time_stamp.to_ne_bytes());
        buf[24..28].copy_from_slice(&prologue.entry_offset.to_ne_bytes());
        buf[28..32].copy_from_slice(&prologue.num_entries.to_ne_bytes());
    }

    /// Allocates an 8-byte aligned slice of `size` bytes in the PerfMemory region.
    /// Returns the byte offset into the region, or `None` on overflow.
    pub fn alloc(&mut self, size: usize) -> Option<usize> {
        let aligned_size = (size + 7) & !7;
        if self.top + aligned_size > self.capacity {
            self.prologue.overflow = self.prologue.overflow.saturating_add(aligned_size as i32);
            Self::write_prologue_to_buf(&self.prologue, &mut self.buffer);
            return None;
        }
        let offset = self.top;
        self.top += aligned_size;
        self.prologue.used = self.top as i32;
        self.prologue.num_entries += 1;
        Self::write_prologue_to_buf(&self.prologue, &mut self.buffer);
        Some(offset)
    }

    /// Writes a `PerfDataEntry`, its NUL-terminated `name`, and initial `data_bytes`
    /// into the region, returning `(entry_offset, data_offset)`.
    pub fn write_entry(
        &mut self,
        name: &str,
        data_type: u8,
        flags: u8,
        data_units: u8,
        data_variability: u8,
        vector_length: usize,
        data_bytes: &[u8],
    ) -> Option<(usize, usize)> {
        let name_len = name.len() + 1; // include NUL terminator
        let name_offset = PerfDataEntry::SIZE;
        let data_offset = (name_offset + name_len + 7) & !7;
        let entry_length = (data_offset + data_bytes.len() + 7) & !7;

        let base = self.alloc(entry_length)?;
        let entry = PerfDataEntry {
            entry_length: entry_length as i32,
            name_offset: name_offset as i32,
            vector_length: vector_length as i32,
            data_type,
            flags,
            data_units,
            data_variability,
            data_offset: data_offset as i32,
        };

        let slice = &mut self.buffer[base..base + entry_length];
        slice[0..4].copy_from_slice(&entry.entry_length.to_ne_bytes());
        slice[4..8].copy_from_slice(&entry.name_offset.to_ne_bytes());
        slice[8..12].copy_from_slice(&entry.vector_length.to_ne_bytes());
        slice[12] = entry.data_type;
        slice[13] = entry.flags;
        slice[14] = entry.data_units;
        slice[15] = entry.data_variability;
        slice[16..20].copy_from_slice(&entry.data_offset.to_ne_bytes());
        slice[name_offset..name_offset + name.len()].copy_from_slice(name.as_bytes());
        slice[name_offset + name.len()] = 0;
        slice[data_offset..data_offset + data_bytes.len()].copy_from_slice(data_bytes);

        Some((base, base + data_offset))
    }

    pub fn update_bytes(&mut self, offset: usize, bytes: &[u8]) {
        if offset + bytes.len() <= self.buffer.len() {
            self.buffer[offset..offset + bytes.len()].copy_from_slice(bytes);
        }
    }

    #[inline]
    pub fn prologue(&self) -> &PerfDataPrologue {
        &self.prologue
    }

    #[inline]
    pub fn used(&self) -> usize {
        self.top
    }

    #[inline]
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    #[inline]
    pub fn is_initialized(&self) -> bool {
        self.initialized
    }

    #[inline]
    pub fn as_bytes(&self) -> &[u8] {
        &self.buffer[..self.top]
    }
}

fn global_perf_memory() -> &'static Mutex<PerfMemoryRegion> {
    static REGION: OnceLock<Mutex<PerfMemoryRegion>> = OnceLock::new();
    REGION.get_or_init(|| Mutex::new(PerfMemoryRegion::new(DEFAULT_PERF_MEMORY_SIZE)))
}

/// Static HotSpot `PerfMemory` API.
pub struct PerfMemory;

impl PerfMemory {
    pub fn initialize() {
        let _ = global_perf_memory();
    }

    pub fn is_initialized() -> bool {
        global_perf_memory().lock().unwrap().is_initialized()
    }

    pub fn used() -> usize {
        global_perf_memory().lock().unwrap().used()
    }

    pub fn capacity() -> usize {
        global_perf_memory().lock().unwrap().capacity()
    }

    pub fn prologue() -> PerfDataPrologue {
        *global_perf_memory().lock().unwrap().prologue()
    }

    pub fn with_region<R, F: FnOnce(&mut PerfMemoryRegion) -> R>(f: F) -> R {
        let mut guard = global_perf_memory().lock().unwrap();
        f(&mut guard)
    }
}
