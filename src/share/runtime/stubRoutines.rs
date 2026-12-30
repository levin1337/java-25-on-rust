/*
 * Port of OpenJDK 25 HotSpot StubRoutines (share/runtime/stubRoutines.hpp / stubRoutines.cpp)
 *
 * Central registry of VM-generated runtime stub entry points (`call_stub`,
 * `catch_exception`, `forward_exception`, arraycopy intrinsics, crypto/CRC32
 * intrinsics, and Loom continuation stubs) plus two-phase VM initialization
 * (`initialize1` / `initialize2`).
 */

use super::stubDeclarations::StubId;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

static INITIALIZED_1: AtomicBool = AtomicBool::new(false);
static INITIALIZED_2: AtomicBool = AtomicBool::new(false);

fn stub_entries() -> &'static Mutex<HashMap<StubId, usize>> {
    static ENTRIES: OnceLock<Mutex<HashMap<StubId, usize>>> = OnceLock::new();
    ENTRIES.get_or_init(|| Mutex::new(HashMap::new()))
}

/// HotSpot `StubRoutines` static facade.
pub struct StubRoutines;

impl StubRoutines {
    /// Phase 1 initialization (before heap / universe init): registers core
    /// call, exception, and atomic stubs.
    pub fn initialize1() {
        if INITIALIZED_1.swap(true, Ordering::AcqRel) {
            return;
        }
        let mut map = stub_entries().lock().unwrap();
        let initial_stubs = [
            StubId::CallStub,
            StubId::CatchException,
            StubId::ForwardException,
            StubId::AtomicXchg,
            StubId::AtomicXchgLong,
            StubId::AtomicCmpxchg,
            StubId::AtomicCmpxchgLong,
            StubId::Fence,
            StubId::VerifyOop,
        ];
        for (idx, id) in initial_stubs.iter().enumerate() {
            map.entry(*id).or_insert(0x1000_0000 + (idx + 1) * 0x100);
        }
    }

    /// Phase 2 initialization (after heap / GC init): registers arraycopy,
    /// crypto, CRC32, and continuation stubs.
    pub fn initialize2() {
        if !INITIALIZED_1.load(Ordering::Acquire) {
            Self::initialize1();
        }
        if INITIALIZED_2.swap(true, Ordering::AcqRel) {
            return;
        }
        let mut map = stub_entries().lock().unwrap();
        let phase2_stubs = [
            StubId::CheckcastCopy,
            StubId::UnsafeCopy,
            StubId::JbyteDisjointArraycopy,
            StubId::JbyteArraycopy,
            StubId::JshortDisjointArraycopy,
            StubId::JshortArraycopy,
            StubId::JintDisjointArraycopy,
            StubId::JintArraycopy,
            StubId::JlongDisjointArraycopy,
            StubId::JlongArraycopy,
            StubId::OopDisjointArraycopy,
            StubId::OopArraycopy,
            StubId::UpdateBytesCrc32,
            StubId::UpdateBytesCrc32c,
            StubId::AescryptEncryptBlock,
            StubId::AescryptDecryptBlock,
            StubId::Sha256ImplCompress,
            StubId::GhashProcessBlocks,
            StubId::ContDoYield,
            StubId::ContThaw,
            StubId::ContReturnBarrier,
        ];
        for (idx, id) in phase2_stubs.iter().enumerate() {
            map.entry(*id).or_insert(0x2000_0000 + (idx + 1) * 0x100);
        }
    }

    #[inline]
    pub fn is_initialized1() -> bool {
        INITIALIZED_1.load(Ordering::Acquire)
    }

    #[inline]
    pub fn is_initialized2() -> bool {
        INITIALIZED_2.load(Ordering::Acquire)
    }

    /// Registers or overrides a stub entry address.
    pub fn set_stub_entry(id: StubId, addr: usize) {
        stub_entries().lock().unwrap().insert(id, addr);
    }

    /// Returns the registered entry address for `id`, or `None`.
    pub fn stub_entry(id: StubId) -> Option<usize> {
        stub_entries().lock().unwrap().get(&id).copied()
    }

    #[inline]
    pub fn call_stub() -> Option<usize> {
        Self::stub_entry(StubId::CallStub)
    }

    #[inline]
    pub fn catch_exception_entry() -> Option<usize> {
        Self::stub_entry(StubId::CatchException)
    }

    #[inline]
    pub fn forward_exception_entry() -> Option<usize> {
        Self::stub_entry(StubId::ForwardException)
    }

    /// Standard IEEE-802.3 CRC-32 update matching HotSpot's `StubRoutines::updateBytesCRC32`
    /// fallback implementation.
    pub fn update_bytes_crc32(crc: u32, buf: &[u8]) -> u32 {
        let mut c = !crc;
        for &b in buf {
            c ^= b as u32;
            for _ in 0..8 {
                let mask = (c & 1).wrapping_neg();
                c = (c >> 1) ^ (0xEDB8_8320 & mask);
            }
        }
        !c
    }
}
