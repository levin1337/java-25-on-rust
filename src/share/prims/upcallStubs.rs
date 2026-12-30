/*
 * Port of OpenJDK 25 HotSpot UpcallStubs (FFM)
 * (share/prims/upcallStubs.cpp)
 */

use std::collections::HashSet;
use std::sync::{Mutex, OnceLock};

static LIVE_UPCALL_STUBS: OnceLock<Mutex<HashSet<usize>>> = OnceLock::new();

fn table() -> &'static Mutex<HashSet<usize>> {
    LIVE_UPCALL_STUBS.get_or_init(|| Mutex::new(HashSet::new()))
}

/// Port of HotSpot `UpcallStubs` (`freeUpcallStub0` / registration).
pub struct UpcallStubs;

impl UpcallStubs {
    pub fn register_stub(addr: usize) {
        table().lock().unwrap().insert(addr);
    }

    pub fn free_upcall_stub(addr: usize) -> bool {
        table().lock().unwrap().remove(&addr)
    }
}
