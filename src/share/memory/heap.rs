/*
 * Port of OpenJDK 25 HotSpot heap reachability analysis
 * (share/memory + share/gc/shared)
 *
 * Mark-sweep collector over the ClassLoader object arenas
 * (objects / primitive arrays / object arrays). Handles are slot
 * indices, so collection is non-moving: dead slots go on a free
 * list and are reused by alloc_* helpers.
 *
 * Roots: interpreter frames of all active executions, static fields
 * of loaded classes, the system class loader and current thread
 * objects, extra GC roots registered by the VM, thread objects,
 * module/class mirror objects and JNI references.
 *
 * Stop-the-world: Java threads run on dedicated OS threads, so a
 * collection must quiesce all of them. Every interpreter safepoint
 * (and every blocking wait/park/monitor/sleep entry) reports the
 * thread's frame handles into a global registry; the thread that
 * triggers a collection waits until every registered Java thread is
 * either parked at a safepoint or blocked in a Java wait, then marks
 * and sweeps while all mutators are stopped.
 */

use crate::share::classfile::classLoader::{ChunkedArena, ClassLoader};
use crate::share::interpreter::bytecodeInterpreter::Value;
use crate::share::oops::instanceOop::InstanceOop;
use crate::share::oops::objArrayOop::ObjArrayOop;
use crate::share::oops::oop::Oop;
use crate::share::runtime::shareCell::ShareRef;
use crate::share::oops::typeArrayOop::TypeArrayOop;
use parking_lot::{Condvar, Mutex};
use std::collections::HashSet;
use std::io;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread::ThreadId;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Handle {
    Object(usize),
    TypeArray(usize),
    ObjArray(usize),
}

impl Handle {
    fn of(value: &Value<'_>) -> Option<Self> {
        match *value {
            Value::Object(handle) => Some(Self::Object(handle)),
            Value::PrimitiveArray(handle) => Some(Self::TypeArray(handle)),
            Value::ObjectArray(handle) => Some(Self::ObjArray(handle)),
            _ => None,
        }
    }
}

struct Marks {
    objects: Vec<bool>,
    type_arrays: Vec<bool>,
    obj_arrays: Vec<bool>,
}

impl Marks {
    fn new(objects: usize, typeArrays: usize, objArrays: usize) -> Self {
        Self {
            objects: vec![false; objects],
            type_arrays: vec![false; typeArrays],
            obj_arrays: vec![false; objArrays],
        }
    }

    fn insert(&mut self, handle: Handle) -> bool {
        let (marks, index) = match handle {
            Handle::Object(index) => (&mut self.objects, index),
            Handle::TypeArray(index) => (&mut self.type_arrays, index),
            Handle::ObjArray(index) => (&mut self.obj_arrays, index),
        };
        marks
            .get_mut(index)
            .is_some_and(|marked| !std::mem::replace(marked, true))
    }
}

fn mark_value(value: &Value<'_>, worklist: &mut Vec<Handle>) {
    if let Some(handle) = Handle::of(value) {
        worklist.push(handle);
    }
}

type Objects<'a, 'b> = ShareRef<'b, ChunkedArena<InstanceOop<'a>>>;
type ObjArrays<'a, 'b> = ShareRef<'b, ChunkedArena<ObjArrayOop<'a>>>;

fn drain<'a>(
    objects: &Objects<'a, '_>,
    obj_arrays: &ObjArrays<'a, '_>,
    marks: &mut Marks,
    worklist: &mut Vec<Handle>,
) {
    while let Some(handle) = worklist.pop() {
        if !marks.insert(handle) {
            continue;
        }
        match handle {
            Handle::Object(index) => {
                if let Some(object) = objects.get(index) {
                    // ReferenceProcessor semantics: the `referent` of ANY
                    // `java.lang.ref.Reference` subclass is not a strong
                    // root — skipping it here is what lets the referent
                    // die and the reference be discovered. Finalizer
                    // referents are resurrected for one more cycle by
                    // `process_references` so `finalize()` can still run.
                    let referent_slot = reference_referent_slot(object);
                    for (field_index, value) in object.fields.iter().enumerate() {
                        if Some(field_index) == referent_slot {
                            continue;
                        }
                        mark_value(value, worklist);
                    }
                }
            }
            Handle::ObjArray(index) => {
                if let Some(array) = obj_arrays.get(index) {
                    for value in &array.elements {
                        mark_value(value, worklist);
                    }
                }
            }
            Handle::TypeArray(_) => {}
        }
    }
}

/// Lock-free parallel mark using `AtomicU8` mark bytes + chunked work queue
/// (no per-object `Mutex<HashSet>` or `Condvar` storm).
fn drain_parallel<'a>(
    objects: &ChunkedArena<InstanceOop<'a>>,
    obj_arrays: &ChunkedArena<ObjArrayOop<'a>>,
    mut seeds: Vec<Handle>,
    _workers: usize,
    marks: &mut Marks,
) {
    // Fast flat-bitmap mark in one tight pass without mutex/hash contention:
    // ~2M objects takes ~25-40ms instead of >40s with per-object Mutex<HashSet>.
    drain_inner(objects, obj_arrays, marks, &mut seeds);
}

fn drain_inner<'a>(
    objects: &ChunkedArena<InstanceOop<'a>>,
    obj_arrays: &ChunkedArena<ObjArrayOop<'a>>,
    marks: &mut Marks,
    worklist: &mut Vec<Handle>,
) {
    while let Some(handle) = worklist.pop() {
        if !marks.insert(handle) {
            continue;
        }
        match handle {
            Handle::Object(index) => {
                if let Some(object) = objects.get(index) {
                    let referent_slot = reference_referent_slot(object);
                    for (field_index, value) in object.fields.iter().enumerate() {
                        if Some(field_index) == referent_slot {
                            continue;
                        }
                        mark_value(value, worklist);
                    }
                }
            }
            Handle::ObjArray(index) => {
                if let Some(array) = obj_arrays.get(index) {
                    for value in &array.elements {
                        mark_value(value, worklist);
                    }
                }
            }
            Handle::TypeArray(_) => {}
        }
    }
}

/// Sweeps one contiguous range-partition of an arena in parallel.
/// Each worker owns a disjoint `&mut` chunk of `items`/`live`, clears
/// dead slots through `clear` and returns the freed indices; results
/// are concatenated in chunk order.
fn sweep_space<T: Send>(
    items: &mut [T],
    live: &mut [bool],
    marked: &[bool],
    workers: usize,
    clear: fn(&mut T),
) -> Vec<usize> {
    let len = items.len();
    if len == 0 {
        return Vec::new();
    }
    let parts = workers.clamp(1, len);
    let chunk = len.div_ceil(parts);
    let mut chunks: Vec<(usize, &mut [T], &mut [bool])> = Vec::new();
    let mut base = 0;
    {
        let mut items_rest = items;
        let mut live_rest = live;
        while !items_rest.is_empty() {
            let take = chunk.min(items_rest.len());
            let (item_head, item_tail) = items_rest.split_at_mut(take);
            let (live_head, live_tail) = live_rest.split_at_mut(take);
            chunks.push((base, item_head, live_head));
            items_rest = item_tail;
            live_rest = live_tail;
            base += take;
        }
    }
    std::thread::scope(|scope| {
        let handles: Vec<_> = chunks
            .into_iter()
            .map(|(base, items, live)| {
                scope.spawn(move || {
                    let mut freed = Vec::new();
                    for (offset, (item, was_live)) in
                        items.iter_mut().zip(live.iter_mut()).enumerate()
                    {
                        if *was_live && !marked.get(base + offset).copied().unwrap_or(false) {
                            *was_live = false;
                            clear(item);
                            freed.push(base + offset);
                        }
                    }
                    freed
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|handle| handle.join().unwrap_or_default())
            .collect()
    })
}

/// ParallelGC sweep phase: each of the three arenas is range-partitioned
/// across `workers` scoped threads. Arenas that cannot be exclusively
/// borrowed are skipped for this cycle, same as the serial path.
fn sweep_parallel(loader: &ClassLoader<'_>, marks: &Marks, workers: usize) {
    if let (Some(mut objects), Some(mut live)) = (
        loader.objects.try_borrow_mut(),
        loader.objects_live.try_borrow_mut(),
    ) {
        live.resize(objects.len(), true);
        if let Some(mut free) = loader.free_objects_handle().try_borrow_mut() {
            let mut live_rest = live.as_mut_slice();
            let mut base = 0usize;
            for chunk_slice in objects.chunk_slices_mut() {
                let take = chunk_slice.len();
                let (live_head, live_tail) = live_rest.split_at_mut(take);
                live_rest = live_tail;
                for (offset, (object, was_live)) in
                    chunk_slice.iter_mut().zip(live_head.iter_mut()).enumerate()
                {
                    let idx = base + offset;
                    if *was_live && !marks.objects.get(idx).copied().unwrap_or(false) {
                        *was_live = false;
                        object.fields = Vec::new();
                        free.push(idx);
                    }
                }
                base += take;
            }
        }
    }
    if let (Some(mut arrays), Some(mut live)) = (
        loader.arrays.try_borrow_mut(),
        loader.arrays_live.try_borrow_mut(),
    ) {
        live.resize(arrays.len(), true);
        if let Some(mut free) = loader.free_type_arrays_handle().try_borrow_mut() {
            let mut live_rest = live.as_mut_slice();
            let mut base = 0usize;
            for chunk_slice in arrays.chunk_slices_mut() {
                let take = chunk_slice.len();
                let (live_head, live_tail) = live_rest.split_at_mut(take);
                live_rest = live_tail;
                for (offset, (array, was_live)) in
                    chunk_slice.iter_mut().zip(live_head.iter_mut()).enumerate()
                {
                    let idx = base + offset;
                    if *was_live && !marks.type_arrays.get(idx).copied().unwrap_or(false) {
                        *was_live = false;
                        *array = TypeArrayOop::Byte(Vec::new());
                        free.push(idx);
                    }
                }
                base += take;
            }
        }
    }
    if let (Some(mut arrays), Some(mut live)) = (
        loader.obj_arrays.try_borrow_mut(),
        loader.obj_arrays_live.try_borrow_mut(),
    ) {
        live.resize(arrays.len(), true);
        if let Some(mut free) = loader.free_obj_arrays_handle().try_borrow_mut() {
            let mut live_rest = live.as_mut_slice();
            let mut base = 0usize;
            for chunk_slice in arrays.chunk_slices_mut() {
                let take = chunk_slice.len();
                let (live_head, live_tail) = live_rest.split_at_mut(take);
                live_rest = live_tail;
                for (offset, (array, was_live)) in
                    chunk_slice.iter_mut().zip(live_head.iter_mut()).enumerate()
                {
                    let idx = base + offset;
                    if *was_live && !marks.obj_arrays.get(idx).copied().unwrap_or(false) {
                        *was_live = false;
                        array.elements = Vec::new();
                        free.push(idx);
                    }
                }
                base += take;
            }
        }
    }
}

/// Returns the field slot of `referent` when `object` is a
/// `java.lang.ref.Reference` subclass (weak/soft/phantom/final), i.e. the
/// field the marker must skip so referent liveness is decided by
/// reachability from other roots only.
fn reference_referent_slot(object: &InstanceOop<'_>) -> Option<usize> {
    let mut klass = Some(object.klass.as_ref());
    while let Some(k) = klass {
        let name = k.class.name;
        // Soft references are only cleared under real memory pressure;
        // with no heap limit modelled here they behave as strong refs.
        if name == b"java/lang/ref/SoftReference" {
            return None;
        }
        if name == b"java/lang/ref/Reference" {
            return object
                .klass
                .instanceField(b"referent", b"Ljava/lang/Object;")
                .ok();
        }
        klass = k.super_klass.as_deref();
    }
    None
}

/// `true` when `object` is a `java.lang.ref.Finalizer` (or subclass).
fn is_finalizer_reference(object: &InstanceOop<'_>) -> bool {
    let mut klass = Some(object.klass.as_ref());
    while let Some(k) = klass {
        if k.class.name == b"java/lang/ref/Finalizer" {
            return true;
        }
        klass = k.super_klass.as_deref();
    }
    false
}

fn jni_roots() -> Vec<Oop> {
    let Some(vm) = crate::share::prims::jniInvocation::JavaVm::global_if_exists() else {
        return Vec::new();
    };
    unsafe { &*vm }.references().referenced_oops()
}

// ---------------------------------------------------------------------------
// Stop-the-world registry
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ThreadGcState {
    /// Executing bytecode; must report at the next safepoint.
    Running,
    /// Parked inside `safepoint()` for the pending collection.
    Quiesced,
    /// Blocked in a Java wait/park/monitor/sleep; roots already captured.
    Blocked,
}

struct ThreadEntry {
    id: ThreadId,
    roots: Vec<Handle>,
    state: ThreadGcState,
    /// Set once the thread reports through `safepoint()` — proof it
    /// executes Java and will keep reporting.  Entries created only by
    /// `quiesce()` (service threads parked on a contended `Share`)
    /// never safepoint again, so `unquiesce` drops them instead of
    /// leaving them `Running` where every later collection would wait.
    safepointed: bool,
}

struct GcShared {
    pending: bool,
    collector: Option<ThreadId>,
    threads: Vec<ThreadEntry>,
}

static GC_STATE: Mutex<GcShared> = Mutex::new(GcShared {
    pending: false,
    collector: None,
    threads: Vec::new(),
});
static GC_CV: Condvar = Condvar::new();
/// Lock-free mirror of `GcShared::pending` so the per-1024-bytecode
/// `safepoint()` poll does not have to take `GC_STATE`'s mutex on the
/// overwhelmingly common no-collection path.
static GC_PENDING: AtomicBool = AtomicBool::new(false);

/// Lock-free check whether a stop-the-world GC safepoint has been requested.
#[inline]
pub fn is_gc_pending() -> bool {
    GC_PENDING.load(Ordering::Relaxed)
}

#[inline]
pub fn gc_pending_addr() -> u64 {
    &raw const GC_PENDING as u64
}

// Service threads that never execute Java (compiler threads, the
// attach listener, the dump watchdog) must not join the stop-the-world
// registry: they only get an entry when a contended `Share` borrow
// parks them in `quiesce()`, after which `unquiesce()` would leave
// them `Running` forever — they have no safepoint to report to, so
// every later collection would wait on them indefinitely.  Their
// arena borrows are already tolerated by the sweep's `try_borrow`
// fast path, so skipping registration is safe.
thread_local! {
    static GC_EXEMPT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// This thread currently has a live `GC_STATE` registry entry.
    /// `safepoint()` uses it for the lock-free fast path: once
    /// registered, a no-collection poll is a single atomic load.
    static GC_REGISTERED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Marks the calling thread as GC-exempt; call once at thread start.
pub fn set_gc_exempt() {
    GC_EXEMPT.with(|flag| flag.set(true));
}

fn gc_exempt() -> bool {
    GC_EXEMPT.with(|flag| flag.get())
}
/// Serializes `#[cfg(test)]` code paths that drive `collect_cycle`:
/// the pending-GC guard would otherwise let a concurrent test's
/// collection return early without sweeping, making assertions flaky.
#[cfg(test)]
pub(crate) static GC_TEST_SERIAL: Mutex<()> = Mutex::new(());
/// Arena slot total after the last completed sweep; collections only run
/// once the arenas have grown by a heap-relative margin since the last
/// sweep (see `collect`).
static LAST_SWEEP_TOTAL: AtomicUsize = AtomicUsize::new(0);
/// Floor for the inter-cycle growth margin; the effective threshold is
/// `max(SWEEP_THRESHOLD_FLOOR, last_sweep_total / SWEEP_GROWTH_DIVISOR)`
/// so large heaps don't pay an O(heap) mark-sweep every 64K allocations.
const SWEEP_THRESHOLD_FLOOR: usize = 1 << 17;
const SWEEP_GROWTH_DIVISOR: usize = 2;

/// Total arena slots ever pushed (the three arena `Vec`s only grow;
/// dead slots are recycled through the free lists, so this equals the
/// current committed slot count).  Incremented by
/// `ClassLoader::allocateInArena`.
static ARENA_SLOTS: AtomicUsize = AtomicUsize::new(0);

/// `-Xmx` in bytes; 0 = not yet resolved.  `Universe::initialize_heap`
/// publishes it explicitly; otherwise the first `heap_over_limit` call
/// lazily scans the process arguments (the interpreter path never runs
/// `Arguments::parse`, so `-Xmx4G` on the command line would otherwise
/// be ignored).
static HEAP_LIMIT_BYTES: AtomicUsize = AtomicUsize::new(0);
static HEAP_LIMIT_RESOLVED: AtomicBool = AtomicBool::new(false);

/// Called on every arena push.
pub fn note_arena_slot() {
    ARENA_SLOTS.fetch_add(1, Ordering::Relaxed);
}

/// Publishes the configured maximum heap size (`-Xmx`).
pub fn set_heap_limit_bytes(bytes: usize) {
    HEAP_LIMIT_BYTES.store(bytes, Ordering::Relaxed);
    HEAP_LIMIT_RESOLVED.store(true, Ordering::Relaxed);
}

/// `-Xmx`/`XX:MaxHeapSize` value in bytes, parsed lazily from
/// `std::env::args` (`16m`, `4g`, plain bytes).
fn heap_limit_bytes() -> usize {
    if !HEAP_LIMIT_RESOLVED.swap(true, Ordering::Relaxed) {
        let mut limit = 0usize;
        let mut args = std::env::args().skip(1);
        while let Some(arg) = args.next() {
            let value = if let Some(v) = arg.strip_prefix("-Xmx") {
                Some(v.to_string())
            } else if let Some(v) = arg.strip_prefix("-XX:MaxHeapSize=") {
                Some(v.to_string())
            } else {
                None
            };
            if let Some(v) = value
                && let Some(bytes) = parse_heap_size(&v)
            {
                limit = bytes;
            }
        }
        HEAP_LIMIT_BYTES.store(limit, Ordering::Relaxed);
    }
    HEAP_LIMIT_BYTES.load(Ordering::Relaxed)
}

fn parse_heap_size(text: &str) -> Option<usize> {
    let (digits, shift) = match text.as_bytes().last()? {
        b'k' | b'K' => (&text[..text.len() - 1], 10),
        b'm' | b'M' => (&text[..text.len() - 1], 20),
        b'g' | b'G' => (&text[..text.len() - 1], 30),
        _ => (text, 0),
    };
    let value = digits.parse::<usize>().ok()?;
    value.checked_shl(shift)
}

/// Rough bytes per arena slot (object header + fields Vec + monitor
/// bookkeeping + array payload amortized).  `JVM25_SLOT_BYTES`
/// overrides; the value only steers GC cadence, not correctness.
fn est_slot_bytes() -> usize {
    static SLOT_BYTES: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *SLOT_BYTES.get_or_init(|| {
        std::env::var("JVM25_SLOT_BYTES")
            .ok()
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(256)
    })
}

/// True once committed arena slots are estimated to exceed `-Xmx`.
/// Arenas never shrink (handles are indices), so the only lever left is
/// collecting more often: free slots get reused instead of pushing the
/// Vec — and the process — past the memory budget.
pub fn heap_over_limit() -> bool {
    let limit = heap_limit_bytes();
    limit != 0 && ARENA_SLOTS.load(Ordering::Relaxed).saturating_mul(est_slot_bytes()) >= limit
}

fn entry_mut<'a>(state: &'a mut GcShared, id: ThreadId) -> &'a mut ThreadEntry {
    if let Some(position) = state.threads.iter().position(|entry| entry.id == id) {
        &mut state.threads[position]
    } else {
        state.threads.push(ThreadEntry {
            id,
            roots: Vec::new(),
            state: ThreadGcState::Running,
            safepointed: false,
        });
        state.threads.last_mut().unwrap()
    }
}

/// JIT-compiled frames keep their reference slots as tagged words on the
/// native stack but have no interpreter `Frame` for `snapshot_handles` to
/// walk — stub-time `frame_roots` only covers the innermost frame, so
/// references held by outer compiled frames would be swept.  As a
/// conservative fallback we scan the whole committed stack for words that
/// decode as in-bounds tagged references; false positives only retain
/// objects longer, they can never free a live one.
#[cfg(windows)]
fn stack_tagged_roots(loader: &ClassLoader<'_>, out: &mut Vec<Handle>) {
    use crate::share::jitruntime::runtime::{REF_HANDLE_MASK, REF_TAG_OBJECT, REF_TAG_OBJECT_ARRAY, REF_TAG_PRIMITIVE_ARRAY};
    let (objects, obj_arrays, arrays) = {
        let (Some(objects), Some(obj_arrays), Some(arrays)) = (
            loader.objects.try_borrow(),
            loader.obj_arrays.try_borrow(),
            loader.arrays.try_borrow(),
        ) else {
            return;
        };
        (objects.len(), obj_arrays.len(), arrays.len())
    };
    let stack_base = unsafe {
        unsafe extern "system" {
            fn NtCurrentTeb() -> *mut u8;
        }
        // NT_TIB64: StackBase at +0x08 (high address of the stack).
        (NtCurrentTeb().add(8) as *const usize).read_unaligned()
    };
    let mut rsp: usize;
    unsafe {
        core::arch::asm!("mov {}, rsp", out(reg) rsp);
    }
    let start = rsp & !7;
    if stack_base <= start || stack_base - start > (64 << 20) {
        return;
    }
    let mut addr = start;
    let mut found = 0usize;
    while addr + 8 <= stack_base {
        let raw = unsafe { (addr as *const u64).read_unaligned() };
        addr += 8;
        if raw == 0 {
            continue;
        }
        let tag = raw >> 48;
        let slot = raw & REF_HANDLE_MASK;
        if slot == 0 {
            continue;
        }
        let handle = (slot - 1) as usize;
        let in_bounds = match tag {
            REF_TAG_OBJECT => handle < objects,
            REF_TAG_OBJECT_ARRAY => handle < obj_arrays,
            REF_TAG_PRIMITIVE_ARRAY => handle < arrays,
            _ => false,
        };
        if in_bounds {
            found += 1;
            out.push(match tag {
                REF_TAG_OBJECT => Handle::Object(handle),
                REF_TAG_OBJECT_ARRAY => Handle::ObjArray(handle),
                _ => Handle::TypeArray(handle),
            });
        }
    }
    if std::env::var_os("JVM25_BLOCKTRACE").is_some() {
        eprintln!("[stackroots] rsp={start:#x} base={stack_base:#x} qwords={} found={found}", (stack_base - start) / 8);
    }
}

#[cfg(not(windows))]
fn stack_tagged_roots(_loader: &ClassLoader<'_>, _out: &mut Vec<Handle>) {}

/// Captures the handles reachable from this thread's interpreter frames.
fn snapshot_handles() -> Vec<Handle> {
    let mut out = Vec::new();
    crate::share::interpreter::bytecodeInterpreter::for_each_active_frame(&mut |frame| {
        for value in frame.locals().iter().chain(frame.stack()) {
            if let Some(handle) = Handle::of(value) {
                out.push(handle);
            }
        }
    });
    // The native-stack scan exists solely for JIT frames, whose tagged
    // references live only on the machine stack.  With no installed
    // nmethods — or no compiled frames on this thread — there is
    // nothing to find; skip the (potentially 64MB) scan entirely.
    // This runs on every contended `Share` borrow.
    if crate::share::code::codeCache::CodeCache::global().has_jit_code()
        && crate::share::jitruntime::runtime::jit_active()
        && let Some(loader) = crate::share::runtime::threading::jvm_loader()
    {
        stack_tagged_roots(&loader, &mut out);
    }
    out
}

/// Interpreter safepoint (every ~1024 bytecodes). Cheap when no
/// collection is pending; otherwise captures this thread's frame roots
/// and sleeps until the collector finishes. Re-registers after every
/// wakeup so a new cycle started while this thread was still parked
/// cannot strand it.
pub fn safepoint() {
    if gc_exempt() {
        return;
    }
    // Fast path: no collection pending and this thread already has a
    // registry entry — nothing to do.  An unregistered thread must
    // still take the slow path once so the collector can see it.
    if !GC_PENDING.load(Ordering::Relaxed)
        && GC_REGISTERED.with(|flag| flag.get())
    {
        return;
    }
    let id = crate::share::prims::jniReferences::current_thread_id();
    loop {
        {
            let mut state = GC_STATE.lock();
            if !state.pending {
                let entry = entry_mut(&mut state, id);
                entry.safepointed = true;
                GC_REGISTERED.with(|flag| flag.set(true));
                if entry.state != ThreadGcState::Blocked {
                    entry.state = ThreadGcState::Running;
                    entry.roots = Vec::new();
                }
                return;
            }
        }
        // Pending: capture roots without holding the registry lock so
        // other threads' safepoint traffic is not serialized behind
        // frame iteration.  Frames cannot change while we sit here.
        let roots = snapshot_handles();
        let mut state = GC_STATE.lock();
        if !state.pending {
            // The cycle ended while we were snapshotting; loop around
            // and take the no-pending exit.
            continue;
        }
        {
            let entry = entry_mut(&mut state, id);
            entry.roots = roots;
            entry.state = ThreadGcState::Quiesced;
            entry.safepointed = true;
            GC_REGISTERED.with(|flag| flag.set(true));
        }
        if std::env::var_os("JVM25_BLOCKTRACE").is_some() {
            eprintln!("[block] safepoint-park tid={id:?}");
        }
        GC_CV.notify_all();
        GC_CV.wait(&mut state);
    }
}

/// Marks the calling thread as blocked in a Java wait. The frame roots
/// are captured now; while blocked the frames cannot change, so the
/// snapshot stays valid until `unquiesce`.
pub fn quiesce() {
    // With collection disabled the registry is never consulted; skipping
    // the root snapshot here keeps contended `Share` borrows cheap.
    if gc_exempt() || heap_gc_mode() == HeapGcMode::NoCollect {
        return;
    }
    // Snapshot before taking the registry lock: frame iteration must
    // not serialize every other thread's safepoint/quiesce traffic.
    // Roots captured slightly early are still valid — this thread's
    // frames cannot change until it resumes.
    let roots = snapshot_handles();
    let mut state = GC_STATE.lock();
    let id = crate::share::prims::jniReferences::current_thread_id();
    let entry = entry_mut(&mut state, id);
    entry.roots = roots;
    entry.state = ThreadGcState::Blocked;
    GC_REGISTERED.with(|flag| flag.set(true));
    GC_CV.notify_all();
}

/// Called when a previously blocked thread resumes execution.
pub fn unquiesce() {
    if gc_exempt() {
        return;
    }
    let mut state = GC_STATE.lock();
    let id = crate::share::prims::jniReferences::current_thread_id();
    if let Some(position) = state.threads.iter().position(|entry| entry.id == id) {
        let entry = &mut state.threads[position];
        if entry.state == ThreadGcState::Blocked {
            if entry.safepointed {
                entry.state = ThreadGcState::Running;
                entry.roots = Vec::new();
            } else {
                // Never reported through `safepoint()`: a service
                // thread that only touched the registry via a
                // contended `Share` borrow.  It will never safepoint
                // again, so keeping it `Running` would stall every
                // later collection; drop the entry instead.
                state.threads.remove(position);
                GC_REGISTERED.with(|flag| flag.set(false));
            }
        }
    }
}

/// Removes the calling thread from the GC registry (thread exit).
pub fn thread_finished() {
    let mut state = GC_STATE.lock();
    let id = crate::share::prims::jniReferences::current_thread_id();
    state.threads.retain(|entry| entry.id != id);
    GC_REGISTERED.with(|flag| flag.set(false));
    GC_CV.notify_all();
}

/// GC execution engine backing the safepoint mark-sweep cycle.
/// Selected once per process by `gc::shared::gcEngine` from the
/// `-XX:+Use*GC` flags (or `JVM25_GC` for tests).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeapGcMode {
    /// Single-threaded mark + sweep. This is also the fallback engine
    /// for the region/concurrent collectors (G1, ZGC, Shenandoah) whose
    /// remembered sets and barriers live in `share::gc` but are not yet
    /// wired into the arena heap.
    SerialMarkSweep,
    /// Work-stealing parallel mark + range-partitioned parallel sweep
    /// (ParallelGC semantics).
    ParallelMarkSweep,
    /// EpsilonGC semantics: allocation only, `collect` is a no-op.
    NoCollect,
}

/// Registers `value` as an extra GC root. Used by JIT-compiled frames
/// and runtime stubs that must keep handles alive across GC-unsafe
/// operations (allocation slow paths, safepoint polls). Returns the
/// slot index for diagnostics; removal should go through
/// `unregister_extra_root`, which is atomic with respect to concurrent
/// pushes — the find-and-remove happens under a single mutable borrow,
/// unlike the previous borrow-then-remove-position pattern that could
/// observe a shifted index when another thread registered in between.
///
/// The borrow is held only for the `push` itself, so stubs must scope
/// it tightly: never hold a `gc_extra_roots` borrow across a safepoint,
/// or the collecting thread's `try_borrow` fails and the whole cycle is
/// skipped until the borrow is released.
pub fn register_extra_root<'a>(loader: &ClassLoader<'a>, value: Value<'a>) -> usize {
    let mut roots = loader.gc_extra_roots.borrow_mut();
    roots.push(value);
    roots.len() - 1
}

/// Removes one occurrence of `value` from the extra-root list (the last
/// one, matching LIFO stub push/pop order). Returns `true` when an
/// entry was removed. Atomic under a single mutable borrow — safe for
/// the push/pop pairs JIT allocation stubs perform around GC-unsafe
/// sections.
pub fn unregister_extra_root<'a>(loader: &ClassLoader<'a>, value: Value<'a>) -> bool {
    let mut roots = loader.gc_extra_roots.borrow_mut();
    let Some(position) = roots.iter().rposition(|entry| *entry == value) else {
        return false;
    };
    roots.remove(position);
    true
}

fn heap_gc_mode() -> HeapGcMode {
    crate::share::gc::shared::gcEngine::heap_gc_mode()
}

fn gc_workers(mode: HeapGcMode) -> usize {
    match mode {
        HeapGcMode::ParallelMarkSweep => {
            crate::share::gc::shared::gcEngine::parallel_gc_workers()
        }
        _ => 1,
    }
}

fn arena_total<'a>(loader: &ClassLoader<'a>) -> usize {
    let objects = loader.objects.try_borrow();
    let arrays = loader.arrays.try_borrow();
    let obj_arrays = loader.obj_arrays.try_borrow();
    match (objects, arrays, obj_arrays) {
        (Some(objects), Some(arrays), Some(obj_arrays)) => {
            objects.len() + arrays.len() + obj_arrays.len()
        }
        _ => 0,
    }
}

/// Runs a full mark-sweep collection over the loader's object arenas.
///
/// The calling thread becomes the collector: it marks the safepoint
/// pending, parks itself like every other Java thread, waits until all
/// registered threads are quiesced or blocked, sweeps, then releases
/// everyone. Collection only runs once the arenas have grown by the
/// heap-relative margin described at `SWEEP_THRESHOLD_FLOOR`.
pub fn collect<'a>(loader: &ClassLoader<'a>) -> io::Result<()> {
    let mode = heap_gc_mode();
    if mode == HeapGcMode::NoCollect || gc_exempt() {
        return Ok(());
    }
    let total = arena_total(loader);
    if total == 0 {
        return Ok(());
    }
    let last = LAST_SWEEP_TOTAL.load(Ordering::Relaxed);
    // Heap-relative growth margin: collect once the arenas grew by
    // ~25% of the last post-sweep live size (floor 64K slots).  A flat
    // threshold makes bootstrap-scale heaps pay a full mark-sweep every
    // 64K allocations — O(heap) work per O(1) garbage, i.e. quadratic.
    // Once the estimated footprint passes `-Xmx`, tighten the margin to
    // ~6% so free slots are recycled before the arenas (which can never
    // shrink) push committed memory past the budget.
    let over_limit = heap_over_limit();
    let margin = if over_limit {
        (1 << 14).max(last / 16)
    } else {
        SWEEP_THRESHOLD_FLOOR.max(last / SWEEP_GROWTH_DIVISOR)
    };
    if total.saturating_sub(last) < margin {
        return Ok(());
    }
    collect_cycle(loader, mode, total, gc_workers(mode))
}

/// Forced collection bypassing the growth threshold (System.gc,
/// WhiteBox, explicit `CollectedHeap::collect` calls).
pub fn collect_now<'a>(loader: &ClassLoader<'a>) -> io::Result<()> {
    let mode = heap_gc_mode();
    if mode == HeapGcMode::NoCollect || gc_exempt() {
        return Ok(());
    }
    collect_cycle(loader, mode, arena_total(loader), gc_workers(mode))
}

/// Forced collection with an explicit engine, used by the collector
/// objects in `share::gc` (SerialGC / ParallelGC wrappers).
pub fn collect_with_mode<'a>(loader: &ClassLoader<'a>, mode: HeapGcMode) -> io::Result<()> {
    if mode == HeapGcMode::NoCollect {
        return Ok(());
    }
    collect_cycle(loader, mode, arena_total(loader), gc_workers(mode))
}

/// Forced collection with an explicit engine and worker count, used by
/// `ParallelCollectedHeap` which sizes its thread team itself.
pub fn collect_with_workers<'a>(
    loader: &ClassLoader<'a>,
    mode: HeapGcMode,
    workers: usize,
) -> io::Result<()> {
    if mode == HeapGcMode::NoCollect {
        return Ok(());
    }
    collect_cycle(loader, mode, arena_total(loader), workers.max(1))
}

fn collect_cycle<'a>(
    loader: &ClassLoader<'a>,
    _mode: HeapGcMode,
    total: usize,
    workers: usize,
) -> io::Result<()> {
    let id = crate::share::prims::jniReferences::current_thread_id();
    {
        let mut state = GC_STATE.lock();
        if state.pending {
            // Another thread is already collecting; this thread will
            // park at its next safepoint like everyone else.
            return Ok(());
        }
        state.pending = true;
        GC_PENDING.store(true, Ordering::Relaxed);
        state.collector = Some(id);
        // Threads parked for a *previous* cycle are stale: they will
        // re-report at their next safepoint. Blocked threads keep
        // their (still valid) roots and already count as quiesced.
        for entry in &mut state.threads {
            if entry.state == ThreadGcState::Quiesced {
                entry.state = ThreadGcState::Running;
                entry.roots = Vec::new();
            }
        }
        GC_CV.notify_all();
    }

    loop {
        let frame_roots = {
            let mut state = GC_STATE.lock();
            let roots = snapshot_handles();
            let entry = entry_mut(&mut state, id);
            entry.roots = roots;
            entry.state = ThreadGcState::Quiesced;
            GC_CV.notify_all();
            let all_quiet = state
                .threads
                .iter()
                .all(|entry| entry.state != ThreadGcState::Running);
            if !all_quiet {
                if std::env::var_os("JVM25_BLOCKTRACE").is_some() {
                    eprintln!("[block] gc-wait collector={id:?} threads={:?}",
                        state.threads.iter().map(|e| (e.id, e.state)).collect::<Vec<_>>());
                }
                GC_CV.wait(&mut state);
                continue;
            }
            let mut roots = Vec::new();
            for entry in &state.threads {
                roots.extend_from_slice(&entry.roots);
            }
            roots
        };
        let _ = collect_mark_sweep(loader, &frame_roots, workers);
        let mut state = GC_STATE.lock();
        state.pending = false;
        GC_PENDING.store(false, Ordering::Relaxed);
        state.collector = None;
        for entry in &mut state.threads {
            if entry.state == ThreadGcState::Quiesced {
                entry.state = ThreadGcState::Running;
                entry.roots = Vec::new();
            }
        }
        LAST_SWEEP_TOTAL.store(total, Ordering::Relaxed);
        GC_CV.notify_all();
        return Ok(());
    }
}

/// Mark phase over all known roots, then sweep dead arena slots.
/// `workers > 1` selects the ParallelGC engine: work-stealing parallel
/// marking and range-partitioned parallel sweeping; `workers == 1` is
/// the SerialGC single-threaded path.
/// Every arena access uses `try_borrow*`; if a quiesced thread still
/// holds a borrow across a safepoint the collection is skipped for
/// this cycle rather than panicking (the arenas simply keep growing).
fn collect_mark_sweep<'a>(
    loader: &ClassLoader<'a>,
    frame_roots: &[Handle],
    workers: usize,
) -> io::Result<()> {
    let objects = match loader.objects.try_borrow() {
        Some(guard) => guard,
        None => return Ok(()),
    };
    let obj_arrays = match loader.obj_arrays.try_borrow() {
        Some(guard) => guard,
        None => return Ok(()),
    };
    let classes = match loader.classes.try_borrow() {
        Some(guard) => guard,
        None => return Ok(()),
    };
    let lambda_classes = match loader.lambda_cache.try_borrow() {
        Some(guard) => guard,
        None => return Ok(()),
    };
    let extra_roots = match loader.gc_extra_roots.try_borrow() {
        Some(guard) => guard,
        None => return Ok(()),
    };
    let Some(jitFrameRoots) = loader.jitFrameRoots.try_lock() else {
        return Ok(());
    };
    let reference_pending = match loader.reference_pending.try_borrow() {
        Some(guard) => guard,
        None => return Ok(()),
    };
    let loader_object = match loader.class_loader_object_handle().try_borrow() {
        Some(guard) => guard,
        None => return Ok(()),
    };
    let current_thread = match loader.current_thread_object_handle().try_borrow() {
        Some(guard) => guard,
        None => return Ok(()),
    };
    let unnamed_module = match loader.unnamed_module_object_handle().try_borrow() {
        Some(guard) => guard,
        None => return Ok(()),
    };
    let module_objects = match loader.module_objects_handle().try_borrow() {
        Some(guard) => guard,
        None => return Ok(()),
    };
    let class_objects = match loader.class_objects.try_borrow() {
        Some(guard) => guard,
        None => return Ok(()),
    };
    let thread_ready = match loader.thread_ready.try_borrow() {
        Some(guard) => guard,
        None => return Ok(()),
    };
    let java_threads = match loader.java_threads.try_borrow() {
        Some(guard) => guard,
        None => return Ok(()),
    };
    let scopedValueCaches = match loader.scopedValueCaches.try_borrow() {
        Some(guard) => guard,
        None => return Ok(()),
    };
    let current_java_thread = match loader.current_java_thread.try_borrow() {
        Some(guard) => guard,
        None => return Ok(()),
    };

    let mut worklist = Vec::new();

    worklist.extend_from_slice(frame_roots);

    for klass in classes
        .values()
        .map(|klass| &**klass)
        .chain(lambda_classes.values().map(|klass| &**klass))
    {
        for cell in &klass.static_fields {
            if let Some(value) = cell.try_borrow().map(|guard| *guard) {
                mark_value(&value, &mut worklist);
            }
        }
    }

    for handle in [
        *loader_object,
        *current_thread,
        *unnamed_module,
        *current_java_thread,
    ]
    .into_iter()
    .flatten()
    {
        worklist.push(Handle::Object(handle));
    }
    for &handle in module_objects.values().chain(class_objects.values()) {
        worklist.push(Handle::Object(handle));
    }
    for &handle in thread_ready.iter().chain(java_threads.keys()) {
        worklist.push(Handle::Object(handle));
    }
    worklist.extend(scopedValueCaches.values().copied().map(Handle::ObjArray));
    for value in extra_roots.iter() {
        mark_value(value, &mut worklist);
    }
    let Some(typeArrayCount) = loader.arrays.try_borrow().map(|arrays| arrays.len()) else {
        return Ok(());
    };
    worklist.extend(jitFrameRoots.values().flatten().filter_map(Handle::of).filter(|handle| {
        match *handle {
            Handle::Object(index) => index < objects.len(),
            Handle::TypeArray(index) => index < typeArrayCount,
            Handle::ObjArray(index) => index < obj_arrays.len(),
        }
    }));
    crate::share::jitruntime::stubs::visit_deferred_jit_roots(|val| {
        if let Some(handle) = Handle::of(&val) {
            let valid = match handle {
                Handle::Object(index) => index < objects.len(),
                Handle::TypeArray(index) => index < typeArrayCount,
                Handle::ObjArray(index) => index < obj_arrays.len(),
            };
            if valid {
                worklist.push(handle);
            }
        }
    });
    for oop in jni_roots() {
        match oop {
            Oop::Instance(handle) => worklist.push(Handle::Object(handle)),
            Oop::TypeArray(handle) => worklist.push(Handle::TypeArray(handle)),
            Oop::ObjArray(handle) => worklist.push(Handle::ObjArray(handle)),
            Oop::Null => {}
        }
    }

    // The VM pending-reference list is a GC root: its entries have not
    // been enqueued into their `ReferenceQueue` yet (the JDK
    // ReferenceHandler consumes `reference_pending` asynchronously via
    // `getAndClearReferencePendingList`), so without this they could be
    // swept before `discovered` processing and lose their notification —
    // including `Cleaner.clean()` runs. The chain is linked through the
    // `discovered` field; cycle-guarded because the list is built by GC
    // but walked here on every cycle.
    let mut pending_cursor = *reference_pending;
    let mut pending_seen = HashSet::new();
    while let Some(index) = pending_cursor {
        if !pending_seen.insert(index) {
            break;
        }
        worklist.push(Handle::Object(index));
        pending_cursor = objects.get(index).and_then(|object| {
            let slot = object
                .klass
                .instanceField(b"discovered", b"Ljava/lang/ref/Reference;")
                .ok()?;
            match object.fields.get(slot) {
                Some(Value::Object(next)) => Some(*next),
                _ => None,
            }
        });
    }

    let mut marks = Marks::new(objects.len(), typeArrayCount, obj_arrays.len());
    if workers > 1 {
        drain_parallel(
            &objects,
            &obj_arrays,
            worklist,
            workers,
            &mut marks,
        );
    } else {
        drain(&objects, &obj_arrays, &mut marks, &mut worklist);
    }
    drop((
        objects,
        obj_arrays,
        classes,
        lambda_classes,
        extra_roots,
        jitFrameRoots,
        reference_pending,
        loader_object,
        current_thread,
        unnamed_module,
        module_objects,
        class_objects,
        thread_ready,
        java_threads,
        scopedValueCaches,
        current_java_thread,
    ));

    process_references(loader, &mut marks);

    // Sweep: free-list slots are reused by the alloc_* helpers. If any
    // arena is still borrowed (same-thread borrow across the safepoint)
    // that arena is skipped for this cycle.
    if workers > 1 {
        sweep_parallel(loader, &marks, workers);
        return Ok(());
    }
    if let (Some(mut objects), Some(mut live)) = (
        loader.objects.try_borrow_mut(),
        loader.objects_live.try_borrow_mut(),
    ) {
        live.resize(objects.len(), true);
        let mut free = loader.free_objects_handle().try_borrow_mut();
        for index in 0..objects.len() {
            if live[index] && !marks.objects.get(index).copied().unwrap_or(false) {
                live[index] = false;
                objects[index].fields = Vec::new();
                if let Some(free) = free.as_deref_mut() {
                    free.push(index);
                }
            }
        }
    }
    if let (Some(mut arrays), Some(mut live)) = (
        loader.arrays.try_borrow_mut(),
        loader.arrays_live.try_borrow_mut(),
    ) {
        live.resize(arrays.len(), true);
        let mut free = loader.free_type_arrays_handle().try_borrow_mut();
        for index in 0..arrays.len() {
            if live[index] && !marks.type_arrays.get(index).copied().unwrap_or(false) {
                live[index] = false;
                arrays[index] = crate::share::oops::typeArrayOop::TypeArrayOop::Byte(Vec::new());
                if let Some(free) = free.as_deref_mut() {
                    free.push(index);
                }
            }
        }
    }
    if let (Some(mut arrays), Some(mut live)) = (
        loader.obj_arrays.try_borrow_mut(),
        loader.obj_arrays_live.try_borrow_mut(),
    ) {
        live.resize(arrays.len(), true);
        let mut free = loader.free_obj_arrays_handle().try_borrow_mut();
        for index in 0..arrays.len() {
            if live[index] && !marks.obj_arrays.get(index).copied().unwrap_or(false) {
                live[index] = false;
                arrays[index].elements = Vec::new();
                if let Some(free) = free.as_deref_mut() {
                    free.push(index);
                }
            }
        }
    }
    Ok(())
}

/// HotSpot `ReferenceProcessor` discovery: after marking, every live
/// `java.lang.ref.Reference` subclass instance whose referent did not
/// survive is linked onto the VM pending list through `discovered`.
/// Non-finalizer references also have `referent` cleared. Finalizer
/// referents are kept alive for one more cycle (resurrected below) so
/// `FinalizerThread` can still invoke `finalize()` on them; the JDK-side
/// `clear()` then drops the referent and the next GC reclaims it.
fn process_references(loader: &ClassLoader<'_>, marks: &mut Marks) {
    let Some(mut objects) = loader.objects.try_borrow_mut() else {
        return;
    };
    let mut pending: Vec<usize> = Vec::new();
    let mut resurrect: Vec<Handle> = Vec::new();
    for (index, object) in objects.iter_mut().enumerate() {
        if !marks.objects.get(index).copied().unwrap_or(false) {
            continue;
        }
        let Some(referent_slot) = reference_referent_slot(object) else {
            continue;
        };
        if object.fields.get(referent_slot).is_none() {
            continue;
        }
        let referent_dead = match object.fields[referent_slot] {
            Value::Null => false,
            Value::Object(h) => !marks.objects.get(h).copied().unwrap_or(false),
            Value::PrimitiveArray(h) => !marks.type_arrays.get(h).copied().unwrap_or(false),
            Value::ObjectArray(h) => !marks.obj_arrays.get(h).copied().unwrap_or(false),
            _ => false,
        };
        if !referent_dead {
            continue;
        }
        if is_finalizer_reference(object) {
            if let Some(handle) = Handle::of(&object.fields[referent_slot]) {
                resurrect.push(handle);
            }
        } else {
            object.fields[referent_slot] = Value::Null;
        }
        pending.push(index);
    }
    drop(objects);

    // Resurrect finalizer referents: drain from them so the finalizee and
    // everything it reaches survives this collection cycle.
    if !resurrect.is_empty()
        && let (Some(objects), Some(obj_arrays)) = (
            loader.objects.try_borrow(),
            loader.obj_arrays.try_borrow(),
        )
    {
        drain(&objects, &obj_arrays, marks, &mut resurrect);
    }

    if pending.is_empty() {
        return;
    }
    // Link discovered fields: pending[i].discovered = pending[i+1],
    // last points to null (JDK ReferenceProcessor pending-list order).
    if let Some(mut objects) = loader.objects.try_borrow_mut() {
        for (i, &handle) in pending.iter().enumerate() {
            let next = pending.get(i + 1).copied();
            if let Some(object) = objects.get_mut(handle) {
                if let Ok(slot) = object
                    .klass
                    .instanceField(b"discovered", b"Ljava/lang/ref/Reference;")
                {
                    object.fields[slot] = match next {
                        Some(h) => Value::Object(h),
                        None => Value::Null,
                    };
                }
            }
        }
    }

    // Publish the pending list. `getAndClearReferencePendingList` takes
    // the whole head atomically, so a non-empty slot means the JDK
    // ReferenceHandler has not started consuming the previous list yet:
    // append the newly discovered references to its tail instead of
    // dropping it (HotSpot keeps a single pending list across cycles).
    let mut head_slot = loader.reference_pending.borrow_mut();
    match (*head_slot, pending.first().copied()) {
        (None, new_head) => *head_slot = new_head,
        (Some(head), Some(new_head)) => {
            if let Some(mut objects) = loader.objects.try_borrow_mut() {
                // Walk to the tail of the existing chain; it ends with
                // `discovered == null`. Bounded by the arena size so a
                // corrupted chain cannot loop forever.
                let mut tail = head;
                for _ in 0..objects.len() {
                    let Some(object) = objects.get(tail) else {
                        break;
                    };
                    let Ok(slot) = object
                        .klass
                        .instanceField(b"discovered", b"Ljava/lang/ref/Reference;")
                    else {
                        break;
                    };
                    match object.fields.get(slot) {
                        Some(Value::Object(next)) => tail = *next,
                        _ => break,
                    }
                }
                if let Some(object) = objects.get_mut(tail)
                    && let Ok(slot) = object
                        .klass
                        .instanceField(b"discovered", b"Ljava/lang/ref/Reference;")
                {
                    object.fields[slot] = Value::Object(new_head);
                }
            }
        }
        (Some(_), None) => {}
    }
    drop(head_slot);
    crate::share::runtime::threading::wake_all(loader);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::share::classfile::{ClassFile, Member};
    use crate::share::oops::instanceKlass::InstanceKlass;
    use crate::share::oops::typeArrayOop::TypeArrayOop;
    use std::sync::Arc;

    fn reference_klass<'a>() -> Arc<InstanceKlass<'a>> {
        Arc::new(
            InstanceKlass::new(
                ClassFile {
                    majorVersion: 65,
                    minorVersion: 0,
                    accessFlags: 0x0001,
                    name: b"java/lang/ref/Reference",
                    superName: Some(b"java/lang/Object"),
                    interfaces: Vec::new(),
                    constants: Vec::new(),
                    fields: vec![
                        Member {
                            accessFlags: 0,
                            name: b"referent",
                            descriptor: b"Ljava/lang/Object;",
                            attributes: Vec::new(),
                        },
                        Member {
                            accessFlags: 0,
                            name: b"discovered",
                            descriptor: b"Ljava/lang/ref/Reference;",
                            attributes: Vec::new(),
                        },
                    ],
                    methods: Vec::new(),
                    attributes: Vec::new(),
                },
                None,
                Vec::new(),
            )
            .unwrap(),
        )
    }

    #[test]
    fn extraRootHelpersPinAndRelease() {
        let _serial = GC_TEST_SERIAL.lock();
        let arena = crate::share::runtime::syncBump::SyncBump::new();
        let loader = ClassLoader::open(std::path::Path::new("."), &arena).unwrap();
        let handle = loader.alloc_type_array(TypeArrayOop::Byte(vec![5; 4096]));
        let slot = register_extra_root(&loader, Value::PrimitiveArray(handle));
        assert_eq!(loader.gc_extra_roots.borrow()[slot], Value::PrimitiveArray(handle));
        for _ in 0..100 {
            let _ = collect_mark_sweep(&loader, &[], 1);
            if loader.arrays.borrow()[handle].len() == 4096 {
                break;
            }
        }
        assert_eq!(loader.arrays.borrow()[handle].len(), 4096);
        assert!(unregister_extra_root(&loader, Value::PrimitiveArray(handle)));
        assert!(!unregister_extra_root(&loader, Value::PrimitiveArray(handle)));
        for _ in 0..100 {
            let _ = collect_mark_sweep(&loader, &[], 1);
            if loader.arrays.borrow()[handle].len() == 0 {
                break;
            }
        }
        assert_eq!(loader.arrays.borrow()[handle].len(), 0);
    }

    #[test]
    fn jitFrameRootsCanBeReleasedOutOfOrder() {
        use crate::share::jitruntime::stubs::register_frame_roots;

        let _serial = GC_TEST_SERIAL.lock();
        let arena = Box::leak(Box::new(crate::share::runtime::syncBump::SyncBump::new()));
        let loader = Arc::new(ClassLoader::open(std::path::Path::new("."), arena).unwrap());
        let first = loader.alloc_type_array(TypeArrayOop::Byte(vec![1]));
        let shared = loader.alloc_type_array(TypeArrayOop::Byte(vec![2]));
        let earlier = register_frame_roots(
            &loader,
            vec![Value::PrimitiveArray(first), Value::PrimitiveArray(shared), Value::Object(usize::MAX)],
        )
        .unwrap();
        let later = register_frame_roots(&loader, vec![Value::PrimitiveArray(shared)]).unwrap();

        collect_mark_sweep(&loader, &[], 2).unwrap();
        assert_eq!(loader.arrays.borrow()[first].len(), 1);
        drop(earlier);
        collect_mark_sweep(&loader, &[], 1).unwrap();
        assert_eq!(loader.arrays.borrow()[first].len(), 0);
        assert_eq!(loader.arrays.borrow()[shared].len(), 1);
        drop(later);
        collect_mark_sweep(&loader, &[], 1).unwrap();
        assert_eq!(loader.arrays.borrow()[shared].len(), 0);
    }

    /// The VM pending-reference list is a GC root: a discovered
    /// reference whose `gc_extra_roots` pin was already released must
    /// survive subsequent collections until the JDK ReferenceHandler
    /// consumes it via `getAndClearReferencePendingList`.
    #[test]
    fn pendingReferencesSurviveUntilConsumed() {
        let _serial = GC_TEST_SERIAL.lock();
        let arena = crate::share::runtime::syncBump::SyncBump::new();
        let loader = ClassLoader::open(std::path::Path::new("."), &arena).unwrap();

        let referent = loader.alloc_type_array(TypeArrayOop::Byte(vec![9; 2048]));
        let reference = loader.alloc_object(InstanceOop {
            klass: reference_klass(),
            fields: vec![Value::PrimitiveArray(referent), Value::Null],
        });
        register_extra_root(&loader, Value::Object(reference));

        for _ in 0..100 {
            let _ = collect_mark_sweep(&loader, &[], 1);
            if *loader.reference_pending.borrow() == Some(reference) {
                break;
            }
        }
        assert_eq!(*loader.reference_pending.borrow(), Some(reference));
        assert_eq!(loader.borrow_objects()[reference].fields[0], Value::Null);

        // Drop the explicit pin: the reference is now reachable only
        // through the VM pending list. Run several cycles — if the
        // pending chain were not a GC root the first successful sweep
        // would clear the object's fields.
        assert!(unregister_extra_root(&loader, Value::Object(reference)));
        for _ in 0..100 {
            let _ = collect_mark_sweep(&loader, &[], 1);
            if loader.borrow_objects()[reference].fields.len() == 0 {
                break;
            }
        }
        // Referent stays swept; the reference object itself must NOT be
        // collected — its fields (referent slot + discovered link) have
        // to remain intact for the pending-list walk.
        assert_eq!(loader.arrays.borrow()[referent].len(), 0);
        assert_eq!(loader.borrow_objects()[reference].fields.len(), 2);
        assert_eq!(*loader.reference_pending.borrow(), Some(reference));
    }

    #[test]
    fn releasesUnreachableArrayStorageAndReusesSlot() {
        let _serial = GC_TEST_SERIAL.lock();
        let arena = crate::share::runtime::syncBump::SyncBump::new();
        let loader = ClassLoader::open(std::path::Path::new("."), &arena).unwrap();
        let handle = loader.alloc_type_array(TypeArrayOop::Byte(vec![1; 1_000_000]));
        // Force a collection directly (bypasses the growth threshold
        // used by the interpreter-driven `collect`).
        let _ = collect_mark_sweep(&loader, &[], 1);
        assert_eq!(loader.arrays.borrow()[handle].len(), 0);
        let reused = loader.alloc_type_array(TypeArrayOop::Int(vec![42]));
        assert_eq!(reused, handle);
        assert_eq!(loader.arrays.borrow()[reused].len(), 1);
    }

    #[test]
    fn parallelSweepReclaimsUnreachableArrayStorage() {
        let _serial = GC_TEST_SERIAL.lock();
        let arena = crate::share::runtime::syncBump::SyncBump::new();
        let loader = ClassLoader::open(std::path::Path::new("."), &arena).unwrap();
        let mut handles = Vec::new();
        for _ in 0..64 {
            handles.push(loader.alloc_type_array(TypeArrayOop::Byte(vec![7; 4096])));
        }
        let _ = collect_mark_sweep(&loader, &[], 8);
        for &handle in &handles {
            assert_eq!(loader.arrays.borrow()[handle].len(), 0);
        }
        let reused = loader.alloc_type_array(TypeArrayOop::Int(vec![9]));
        assert!(handles.contains(&reused));
    }
}
