/*
 * Runtime stubs for JIT-compiled code (HotSpot `runtime/` stubs
 * analogue), Windows x64.
 *
 * Every `RuntimeStub` variant gets a real address in `stub_map()`.
 * The address points at a small machine-code *trampoline* emitted
 * into an RWX arena (`publish_executable`); the trampoline
 *
 *   1. reserves the 32-byte Win64 shadow space and calls the matching
 *      `extern "C"` Rust handler.  rcx/rdx/r8/r9 carry the lowered
 *      operands and rbp carries the JIT frame base (5th argument),
 *   2. saves the handler's rax result, then calls `stub_flow_check`
 *      which reports whether a pending outcome (thrown throwable or
 *      deopt request) was recorded in TLS,
 *   3. if no outcome is pending the trampoline restores rax and
 *      returns to the JIT call site,
 *   4. otherwise it abandons the JIT frame that called the stub:
 *      `jit_unwind` performs that frame's epilogue (`rsp = rbp + 16`,
 *      `rbp = [rbp]`) and jumps to its return address — always the
 *      post-call landing pad inside `runtime::invoke_raw`, because
 *      every JIT activation is entered through `call rax` there.
 *      `try_invoke` consumes the pending outcome and reports it to
 *      its invoker; when that invoker is itself a `CallMethod`
 *      handler running under another JIT frame, the handler re-arms
 *      the pending channel and the next trampoline unwinds the next
 *      frame — so nested JIT→JIT and JIT→stub→interpreter→JIT
 *      chains cascade correctly to the outermost `try_invoke`.
 *
 * Heap handlers resolve constant-pool sites through the leaked
 * `StubSite` pointer carried as a `ConstI64` operand, operate on the
 * same handle-based object arenas as the interpreter
 * (`ClassLoader::borrow_objects`/`arrays`/`obj_arrays`) and publish
 * every statically-allocated frame slot range as a conservative GC
 * root set for the duration of the call.
 */

use super::runtime::{self, decode_ref, encode_ref};
use crate::share::c1::asm::codeBuffer::CodeBuffer;
use crate::share::c1::c1_LIR::{RuntimeStub, StubSite};
use crate::share::classfile::classFileParser::Constant;
use crate::share::classfile::classLoader::{CallSiteKey, ClassLoader, FieldResolution, FieldSiteKey};
use crate::share::classfile::systemDictionary::SystemDictionary;
use crate::share::interpreter::bytecodeInterpreter::{self, Value};
use crate::share::interpreter::linkResolver::LinkResolver;
use crate::share::memory::heap;
use crate::share::oops::arrayKlass::ArrayKlass;
use crate::share::oops::instanceKlass::InstanceKlass;
use crate::share::oops::instanceOop::InstanceOop;
use crate::share::oops::typeArrayOop::Element;
use crate::share::runtime::javaCalls::{JavaCallArguments, JavaCalls};
use crate::share::runtime::threading;
use std::collections::BTreeMap;
use std::io;
use std::sync::{Arc, Mutex, OnceLock};

/// Same poll throttle as the interpreter safepoint cadence.
const SAFEPOINT_POLL_STRIDE: u32 = 256;

/// Process-wide arena keeping emitted stub trampolines and installed
/// nmethod code alive.  Like HotSpot's code cache, pages are never
/// returned to the OS once published (sweeping marks nmethods
/// non-entrant/zombie but does not unmap in this port).
static EXEC_ARENA: OnceLock<Mutex<Vec<CodeBuffer>>> = OnceLock::new();

fn arena() -> &'static Mutex<Vec<CodeBuffer>> {
    EXEC_ARENA.get_or_init(|| Mutex::new(Vec::new()))
}

/// Metadata `try_invoke` needs to root a compiled frame: how many
/// 8-byte slots below `rbp` may contain references, plus the offset
/// of an epilogue sequence `jit_unwind` can jump to so callee-saved
/// registers are restored before returning to `invoke_raw`.
#[derive(Clone, Copy, Debug, Default)]
pub struct ExecutableMeta {
    pub frame_qwords: usize,
    /// Byte offset of a `lea rsp,[rbp-8k]; <saved-reg pops>; pop rbp;
    /// ret` sequence, or 0 when the code has no recognizable epilogue
    /// (C1 frames unwind with the legacy rsp=rbp+16 path).
    pub epilogue_off: u32,
}

static EXEC_META: OnceLock<Mutex<BTreeMap<usize, ExecutableMeta>>> = OnceLock::new();

thread_local! {
    static EXEC_META_CACHE: [std::cell::Cell<Option<(usize, ExecutableMeta)>>; 64] =
        const { [const { std::cell::Cell::new(None) }; 64] };
}

fn exec_meta() -> &'static Mutex<BTreeMap<usize, ExecutableMeta>> {
    EXEC_META.get_or_init(|| Mutex::new(BTreeMap::new()))
}

fn executable_meta(addr: usize) -> Option<ExecutableMeta> {
    EXEC_META_CACHE.with(|cache| {
        let index = (addr >> 16) & (cache.len() - 1);
        let slot = &cache[index];
        if let Some((cached_addr, meta)) = slot.get()
            && cached_addr == addr
        {
            return Some(meta);
        }
        let meta = exec_meta().lock().unwrap().get(&addr).copied()?;
        // The executable arena owns this buffer for the process lifetime.
        // Once published, its address and metadata cannot be reused.
        slot.set(Some((addr, meta)));
        Some(meta)
    })
}

/// Publishes `code` with explicit frame metadata and registers `meta`
/// for the returned entry address.  Returns `None` when the arena
/// allocation failed.
pub fn publish_executable_meta(code: &[u8], reserve: usize, meta: ExecutableMeta) -> Option<usize> {
    let want = reserve.max(code.len()).max(4096);
    let buf = CodeBuffer::new(want).ok()?;
    buf.write(code).ok()?;
    buf.flush_icache();
    let addr = buf.base() as usize;
    arena().lock().unwrap().push(buf);
    exec_meta().lock().unwrap().insert(addr, meta);
    Some(addr)
}

/// Number of frame qwords registered for the nmethod at `addr`
/// (0 for unknown addresses — conservative rooting then scans
/// nothing, matching the previous primitive-only behaviour).
pub fn frame_qwords_for(addr: usize) -> usize {
    thread_local! {
        static FQ_CACHE: std::cell::RefCell<[(usize, u64, usize); 512]> =
            const { std::cell::RefCell::new([(0, 0, 0); 512]) };
    }
    let epoch = crate::share::oops::methodCounters::compiled_epoch();
    let slot = (addr >> 4) & 511;
    let cached = FQ_CACHE.with(|c| {
        let entry = c.borrow()[slot];
        if entry.0 == addr && entry.1 == epoch {
            Some(entry.2)
        } else {
            None
        }
    });
    if let Some(qwords) = cached {
        return qwords;
    }
    let qwords = executable_meta(addr).map_or(0, |meta| meta.frame_qwords);
    FQ_CACHE.with(|c| c.borrow_mut()[slot] = (addr, epoch, qwords));
    qwords
}

/// Epilogue offset registered for the nmethod at `addr` (0 = none).
pub fn epilogue_off_for(addr: usize) -> u32 {
    executable_meta(addr).map_or(0, |meta| meta.epilogue_off)
}

/// Scans emitted code for the C2 epilogue shape
/// `48 8d 65 <disp8>` (`lea rsp,[rbp+disp8]`, disp8 = -8*saved) followed
/// by exactly `saved` register pops and `5d c3` (`pop rbp; ret`).
/// Every Return emits an identical epilogue, so the first match is a
/// valid unwind landing pad.  Returns the offset or 0.
fn find_epilogue_off(code: &[u8]) -> u32 {
    for i in 0..code.len().saturating_sub(4) {
        if code[i] != 0x48 || code[i + 1] != 0x8d || code[i + 2] != 0x65 {
            continue;
        }
        let disp = code[i + 3] as i8 as i32;
        if disp > 0 || disp % 8 != 0 {
            continue;
        }
        let saved = (-disp / 8) as usize;
        let mut j = i + 4;
        let mut pops = 0usize;
        while pops < saved {
            if j >= code.len() {
                break;
            }
            if code[j] == 0x41 && j + 1 < code.len() && (0x58..=0x5f).contains(&code[j + 1]) {
                j += 2;
            } else if (0x58..=0x5f).contains(&code[j]) {
                j += 1;
            } else {
                break;
            }
            pops += 1;
        }
        if pops == saved
            && j + 1 < code.len()
            && code[j] == 0x5d
            && code[j + 1] == 0xc3
        {
            return i as u32;
        }
    }
    0
}

/// Parses the standard prologue (`push rbp; mov rbp,rsp`, then any
/// callee-saved `push`es, then `sub rsp,imm`) emitted by
/// `X86Emitter::emit_prologue` to recover the total frame size in
/// qwords.  The C2 emitter pushes saved registers between `mov rbp,rsp`
/// and `sub rsp`, so the scan must skip push encodings (`[REX] 50+r`)
/// instead of expecting `sub` immediately at offset 4.
fn prologue_frame_qwords(code: &[u8]) -> usize {
    if code.len() < 4 || code[0] != 0x55 || code[1] != 0x48 || code[2] != 0x89 || code[3] != 0xe5 {
        return 0;
    }
    let mut i = 4;
    let mut pushes = 0usize;
    loop {
        // Skip an optional REX prefix (0x40-0x4f) — emit_push only emits
        // one for r8-r15, but accept any here.
        let mut j = i;
        if j < code.len() && (0x40..=0x4f).contains(&code[j]) {
            j += 1;
        }
        if j < code.len() && (0x50..=0x57).contains(&code[j]) {
            pushes += 1;
            i = j + 1;
            continue;
        }
        break;
    }
    if i + 7 <= code.len() && code[i] == 0x48 && code[i + 1] == 0x81 && code[i + 2] == 0xec {
        let size = i32::from_le_bytes(code[i + 3..i + 7].try_into().unwrap()) as usize;
        return pushes + size / 8;
    }
    if i + 4 <= code.len() && code[i] == 0x48 && code[i + 1] == 0x83 && code[i + 2] == 0xec {
        return pushes + (code[i + 3] as usize) / 8;
    }
    pushes
}

/// Publishes `code` at offset 0 of a fresh RWX region reserved to at
/// least `reserve` bytes and returns the entry address.  The backing
/// `CodeBuffer` is kept in the arena so the pages stay mapped and
/// executable for the lifetime of the VM.  Frame metadata is derived
/// from the prologue so `try_invoke` can root compiled reference
/// slots during runtime-stub calls.
pub fn publish_executable(code: &[u8], reserve: usize) -> Option<usize> {
    let meta = ExecutableMeta {
        frame_qwords: prologue_frame_qwords(code),
        epilogue_off: find_epilogue_off(code),
    };
    publish_executable_meta(code, reserve, meta)
}

// ---------------------------------------------------------------------------
// Conservative GC rooting for compiled frames.
// ---------------------------------------------------------------------------

/// RAII guard that publishes the JIT frame's reference-capable slots
/// to `ClassLoader::jitFrameRoots` for the duration of a runtime
/// stub call.  The compiled frame has no live-PC map, so every
/// 8-byte slot below `rbp` (locals, operand stack, temps and frame
/// padding) is scanned conservatively: any word that decodes as a
/// valid tagged reference is submitted for validation by GC. False
/// positives only retain objects longer; they can
/// never free a live one.
/// Public wrapper so `runtime::invoke_osr` can pin marshal-buffer
/// references for the duration of an OSR-compiled call.
pub fn register_frame_roots(
    loader: &Arc<ClassLoader<'static>>,
    values: Vec<Value<'static>>,
) -> Option<FrameRoots> {
    FrameRoots::register(loader, values)
}

pub struct FrameRoots {
    loader: Arc<ClassLoader<'static>>,
    key: usize,
}

thread_local! {
    // Checked-out buffers stay registered as roots until their guards drop.
    // Keep at most one spare per thread for successive runtime stubs.
    static ROOT_BUFFER: std::cell::RefCell<Vec<Value<'static>>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

fn recycle_root_buffer(mut values: Vec<Value<'static>>) {
    if values.capacity() <= 1024 {
        values.clear();
        let _ = ROOT_BUFFER.try_with(|buffer| {
            let mut buffer = buffer.borrow_mut();
            if values.capacity() > buffer.capacity() {
                *buffer = values;
            }
        });
    }
}

impl FrameRoots {
    fn register(loader: &Arc<ClassLoader<'static>>, values: Vec<Value<'static>>) -> Option<Self> {
        if values.is_empty() {
            recycle_root_buffer(values);
            return None;
        }
        let key = values.as_ptr() as usize;
        loader.jitFrameRoots.lock().insert(key, values);
        Some(Self {
            loader: Arc::clone(loader),
            key,
        })
    }
}

impl Drop for FrameRoots {
    fn drop(&mut self) {
        let values = self.loader.jitFrameRoots.lock().remove(&self.key);
        if let Some(values) = values {
            recycle_root_buffer(values);
        }
    }
}

/// Deferred JIT frame root registration: instead of scanning up to 12k
/// qwords on every `h_call_method` and locking the global `jitFrameRoots`
/// map twice per call, each thread records `(frame, qwords, args_ptr, n_args)`
/// in a per-thread `Vec` registered once at thread startup.  GC only scans
/// these frames if a collection actually fires.
#[derive(Clone, Copy)]
struct DeferredJitFrame {
    frame: u64,
    qwords: usize,
    args_ptr: u64,
    n_args: usize,
}

struct LocalJitStack {
    seq: std::sync::atomic::AtomicU64,
    frames: std::cell::UnsafeCell<Vec<DeferredJitFrame>>,
    last_nm: std::sync::atomic::AtomicUsize,
}

unsafe impl Sync for LocalJitStack {}

static DEFERRED_THREAD_STACKS: std::sync::LazyLock<
    parking_lot::Mutex<Vec<Arc<LocalJitStack>>>,
> = std::sync::LazyLock::new(|| parking_lot::Mutex::new(Vec::new()));

thread_local! {
    static LOCAL_JIT_FRAMES: Arc<LocalJitStack> = {
        let stack = Arc::new(LocalJitStack {
            seq: std::sync::atomic::AtomicU64::new(0),
            frames: std::cell::UnsafeCell::new(Vec::with_capacity(64)),
            last_nm: std::sync::atomic::AtomicUsize::new(0),
        });
        DEFERRED_THREAD_STACKS.lock().push(Arc::clone(&stack));
        stack
    };
}

pub(crate) fn set_thread_last_nmethod(addr: usize) {
    let _ = LOCAL_JIT_FRAMES.try_with(|s| {
        s.last_nm.store(addr, std::sync::atomic::Ordering::Relaxed);
    });
}

struct DeferredFrameGuard {
    pushed: bool,
}

impl DeferredFrameGuard {
    #[inline]
    fn enter(frame: u64, qwords: usize, args_ptr: u64, n_args: usize) -> Self {
        if (frame == 0 || qwords == 0) && (n_args == 0 || args_ptr == 0) {
            return Self { pushed: false };
        }
        LOCAL_JIT_FRAMES.with(|stack| {
            use std::sync::atomic::Ordering;
            let s = stack.seq.load(Ordering::Relaxed);
            stack.seq.store(s.wrapping_add(1), Ordering::Release);
            unsafe {
                (&mut *stack.frames.get()).push(DeferredJitFrame {
                    frame,
                    qwords,
                    args_ptr,
                    n_args,
                });
            }
            stack.seq.store(s.wrapping_add(2), Ordering::Release);
        });
        Self { pushed: true }
    }
}

impl Drop for DeferredFrameGuard {
    #[inline]
    fn drop(&mut self) {
        if self.pushed {
            let _ = LOCAL_JIT_FRAMES.try_with(|stack| {
                use std::sync::atomic::Ordering;
                let s = stack.seq.load(Ordering::Relaxed);
                stack.seq.store(s.wrapping_add(1), Ordering::Release);
                unsafe {
                    (&mut *stack.frames.get()).pop();
                }
                stack.seq.store(s.wrapping_add(2), Ordering::Release);
            });
        }
    }
}

pub(crate) fn visit_deferred_jit_roots(mut visit: impl FnMut(Value<'static>)) {
    use std::sync::atomic::Ordering;
    let Some(stacks) = DEFERRED_THREAD_STACKS.try_lock() else {
        return;
    };
    for stack in stacks.iter() {
        let s1 = stack.seq.load(Ordering::Acquire);
        if s1 & 1 != 0 {
            continue;
        }
        let snapshot = unsafe { (&*stack.frames.get()).clone() };
        let s2 = stack.seq.load(Ordering::Acquire);
        if s1 != s2 {
            continue;
        }
        for f in snapshot.iter() {
            if f.frame != 0 && f.qwords != 0 {
                for i in 0..f.qwords {
                    let addr = f.frame.wrapping_sub(8 + (i as u64) * 8);
                    let raw = unsafe { (addr as *const u64).read_unaligned() };
                    if let Some(val) = runtime::frameRoot(raw) {
                        visit(val);
                    }
                }
            }
            if f.n_args != 0 && f.args_ptr != 0 {
                let slice = unsafe { std::slice::from_raw_parts(f.args_ptr as *const u64, f.n_args) };
                for &raw in slice {
                    if let Some(val) = runtime::frameRoot(raw) {
                        visit(val);
                    }
                }
            }
        }
    }
}

/// Scans `frame_qwords` slots below the JIT `rbp` (`frame`) and pushes
/// every well-formed tagged reference onto `jitFrameRoots`. Returns
/// `None` when there is nothing to protect (no loader, empty frame or
/// no candidate roots) so callers can use `let _roots = ...` cheaply.
fn frame_roots(loader: &Arc<ClassLoader<'static>>, frame: u64) -> Option<FrameRoots> {
    frame_roots_with_args(loader, frame, &[])
}

/// Combined frame + call-argument root registration so `h_call_method`
/// only acquires `jitFrameRoots` once instead of twice per call.
fn frame_roots_with_args(
    loader: &Arc<ClassLoader<'static>>,
    frame: u64,
    extra: &[Value<'static>],
) -> Option<FrameRoots> {
    let qwords = runtime::current_frame_qwords();
    if (frame == 0 || qwords == 0) && extra.is_empty() {
        return None;
    }
    let mut roots = ROOT_BUFFER.with(|buffer| std::mem::take(&mut *buffer.borrow_mut()));
    if frame != 0 && qwords != 0 {
        roots.extend((0..qwords).filter_map(|i| {
            let addr = frame.wrapping_sub(8 + (i as u64) * 8);
            let raw = unsafe { (addr as *const u64).read_unaligned() };
            runtime::frameRoot(raw)
        }));
    }
    for &v in extra {
        if matches!(
            v,
            Value::Object(_) | Value::ObjectArray(_) | Value::PrimitiveArray(_)
        ) {
            roots.push(v);
        }
    }
    FrameRoots::register(loader, roots)
}

// ---------------------------------------------------------------------------
// Shared stub helpers.
// ---------------------------------------------------------------------------

/// Handler signature: rcx/rdx/r8/r9 carry the lowered operands and
/// rbp (the JIT frame base) is passed as the fifth argument so heap
/// handlers can root the frame.  The return value is the raw rax
/// result; exceptional exits are signalled exclusively through the
/// pending-outcome channel checked by the trampoline.
type StubHandler = unsafe extern "C" fn(u64, u64, u64, u64, u64) -> u64;

/// Trampoline-side flow check: returns 1 when a pending outcome was
/// recorded (the trampoline then unwinds to `invoke_raw`), 0 to
/// continue in JIT code with rax as the stub result.
extern "C" fn stub_flow_check() -> u64 {
    u64::from(runtime::pending_active())
}

fn deopt() -> u64 {
    runtime::set_pending_deopt();
    0
}

fn loader_or_deopt() -> Option<&'static Arc<ClassLoader<'static>>> {
    match threading::jvm_loader_ref() {
        Some(loader) => Some(loader),
        None => {
            runtime::set_pending_deopt();
            None
        }
    }
}

/// Borrows the site triple (owner class, member name, descriptor)
/// from a leaked `StubSite` pointer operand.  `None` means the
/// constant-pool index was never resolved — always a deopt.
fn site_slices(ptr: u64) -> Option<(&'static [u8], &'static [u8], &'static [u8])> {
    if ptr == 0 || !crate::share::c1::c1_LIR::is_stub_site(ptr) {
        return None;
    }
    let site = unsafe { &*(ptr as *const StubSite) };
    Some(unsafe { site.as_slices() })
}

/// Converts an interpreter `Value` read from the heap into the raw
/// word a compiled dst slot expects.  Reference values go through the
/// tagged encoding; lightweight strings and class mirrors are
/// materialized into real heap objects first so they can cross the
/// boundary (mirrors `bytecodeInterpreter`'s materialization on
/// field/call boundaries).
fn heap_value_to_raw(loader: &ClassLoader<'static>, value: &Value<'static>) -> Option<u64> {
    match value {
        Value::Int(v) => Some(*v as u32 as u64),
        Value::Long(v) => Some(*v as u64),
        Value::Float(f) => Some(f.to_bits() as u64),
        Value::Double(d) => Some(d.to_bits()),
        _ => {
            if let Some(raw) = encode_ref(value) {
                return Some(raw);
            }
            let depth = runtime::current_depth();
            match value {
                Value::String(_) | Value::HostString(_) => {
                    let materialized = crate::share::prims::stringNatives::materialize(
                        loader,
                        *value,
                        &mut io::sink(),
                        depth + 1,
                    )
                    .ok()??;
                    encode_ref(&materialized)
                }
                Value::ClassMirror(_) => {
                    let materialized =
                        crate::share::prims::classNatives::materialize_class(loader, *value)
                            .ok()??;
                    encode_ref(&materialized)
                }
                _ => None,
            }
        }
    }
}

/// Converts a raw operand word into the `Value` stored into an
/// instance/static field or primitive array, applying the JVM
/// narrowing rules for `Z`/`B`/`C`/`S` fields exactly like the
/// interpreter's `putfield`/`putstatic` paths.
fn raw_to_field_value(raw: u64, descriptor: &[u8]) -> Value<'static> {
    match descriptor.first().copied() {
        Some(b'J') => Value::Long(raw as i64),
        Some(b'F') => Value::Float(f32::from_bits(raw as u32)),
        Some(b'D') => Value::Double(f64::from_bits(raw)),
        Some(b'L') | Some(b'[') => decode_ref(raw),
        Some(b'Z') => Value::Int((raw as u32 as i32) & 1),
        Some(b'B') => Value::Int(i32::from((raw as u32) as u8 as i8)),
        Some(b'C') => Value::Int(i32::from((raw as u32) as u16)),
        Some(b'S') => Value::Int(i32::from((raw as u32 as i32) as i16)),
        _ => Value::Int(raw as u32 as i32),
    }
}

/// Maps an allocation failure to the JVM exception the interpreter
/// would raise: `NegativeArraySizeException` for negative lengths,
/// otherwise a linkage/deopt fallback (the interpreter reproduces
/// the precise linkage error on re-execution).
fn alloc_error(error: &io::Error) -> u64 {
    if error.to_string().contains("Negative") {
        return throw_java(
            b"java/lang/NegativeArraySizeException",
            Some(&error.to_string()),
        );
    }
    deopt()
}

/// Runs `<clinit>` for `target` and translates failures into the
/// pending channel.  Throwable-carrying errors become pending throws;
/// plain errors deopt so the interpreter raises them precisely.
fn initialize_or_fail(
    loader: &Arc<ClassLoader<'static>>,
    target: &Arc<crate::share::oops::instanceKlass::InstanceKlass<'static>>,
) -> u64 {
    let depth = runtime::current_depth();
    match bytecodeInterpreter::initialize(loader, target, &mut io::sink(), depth + 1) {
        Ok(()) => 0,
        Err(error) => {
            if let Some(handle) = bytecodeInterpreter::throwable_of(&error) {
                runtime::set_pending_throw(handle);
            } else {
                runtime::set_pending_deopt();
            }
            1
        }
    }
}

/// Builds a real throwable object for `class_name` through the
/// interpreter's object arena and records it as the pending outcome.
/// Falls back to deoptimization when the throwable cannot be
/// materialized (e.g. bootstrap without a loader) so the interpreter
/// raises the failure itself.
#[track_caller]
fn throw_java(class_name: &'static [u8], message: Option<&str>) -> u64 {
    static traceExceptions: OnceLock<bool> = OnceLock::new();
    if *traceExceptions.get_or_init(|| std::env::var_os("JVM25_TRACE_EXC").is_some()) {
        eprintln!(
            "[jit-exception] {} at {}",
            String::from_utf8_lossy(class_name),
            std::panic::Location::caller()
        );
    }
    let Some(loader) = threading::jvm_loader() else {
        runtime::set_pending_deopt();
        return 0;
    };
    let depth = runtime::current_depth();
    let mut sink = io::sink();
    match bytecodeInterpreter::throwableObject(
        &loader,
        &mut sink,
        depth,
        class_name,
        message,
    ) {
        Ok(handle) => {
            runtime::set_pending_throw(handle);
        }
        Err(_) => {
            runtime::set_pending_deopt();
        }
    }
    0
}

// ---------------------------------------------------------------------------
// Exception / control-flow stubs.
// ---------------------------------------------------------------------------

thread_local! {
    static SAFEPOINT_COUNTDOWN: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// `SafepointPoll`: lets a running compiled loop participate in the
/// stop-the-world GC protocol.  Throttled like the interpreter's
/// safepoint cadence.  The frame roots guard keeps every reference
/// slot visible to the GC while the world is stopped.
unsafe extern "C" fn h_safepoint_poll(_a: u64, _b: u64, _c: u64, _d: u64, frame: u64) -> u64 {
    let fire = SAFEPOINT_COUNTDOWN.with(|c| {
        let v = c.get();
        if v <= 1 {
            c.set(SAFEPOINT_POLL_STRIDE);
            true
        } else {
            c.set(v - 1);
            false
        }
    });
    if fire && heap::is_gc_pending() {
        let _roots = threading::jvm_loader().and_then(|loader| frame_roots(&loader, frame));
        heap::safepoint();
    }
    // Compiled-to-compiled calls bypass the interpreter's SOE guard; the
    // loop-header poll is the only periodic native-stack checkpoint JIT
    // code reaches, so enforce the limit here as well.
    if threading::stack_near_overflow() {
        return throw_java(b"java/lang/StackOverflowError", None);
    }
    0
}

unsafe extern "C" fn h_arithmetic_exception(_a: u64, _b: u64, _c: u64, _d: u64, _f: u64) -> u64 {
    throw_java(b"java/lang/ArithmeticException", Some("/ by zero"))
}

unsafe extern "C" fn h_null_pointer_exception(_a: u64, _b: u64, _c: u64, _d: u64, _f: u64) -> u64 {
    throw_java(b"java/lang/NullPointerException", None)
}

unsafe extern "C" fn h_array_index_out_of_bounds(_a: u64, _b: u64, _c: u64, _d: u64, _f: u64) -> u64 {
    throw_java(b"java/lang/ArrayIndexOutOfBoundsException", None)
}

unsafe extern "C" fn h_array_store_exception(_a: u64, _b: u64, _c: u64, _d: u64, _f: u64) -> u64 {
    throw_java(b"java/lang/ArrayStoreException", None)
}

/// `athrow`: arg0 is the tagged throwable reference (0 == null,
/// which the JVM specifies must raise NullPointerException instead).
/// The throwable must resolve to a `java.lang.Throwable` subclass,
/// matching the interpreter's VerifyError check.
unsafe extern "C" fn h_throw(obj: u64, _b: u64, _c: u64, _d: u64, frame: u64) -> u64 {
    let _roots = threading::jvm_loader().and_then(|loader| frame_roots(&loader, frame));
    if obj == 0 {
        return throw_java(b"java/lang/NullPointerException", None);
    }
    let Some(loader) = loader_or_deopt() else { return 0 };
    let handle = match decode_ref(obj) {
        Value::Object(handle) => handle,
        _ => return deopt(),
    };
    let is_throwable = {
        let objects = loader.borrow_objects();
        objects.get(handle).is_some_and(|object| {
            object.klass.class.name == b"java/lang/Throwable"
                || SystemDictionary::is_subclass_of(&object.klass, b"java/lang/Throwable")
        })
    };
    if is_throwable {
        runtime::set_pending_throw(handle);
    } else {
        throw_java(b"java/lang/VerifyError", Some("athrow operand is not a Throwable"));
    }
    0
}

/// `Deoptimize`: explicit uncommon-trap request (used by stubs that
/// cannot service the operation natively).
unsafe extern "C" fn h_deoptimize(_a: u64, _b: u64, _c: u64, _d: u64, _f: u64) -> u64 {
    runtime::set_pending_deopt();
    0
}

/// Monitor enter/exit use `monitorKey` on the decoded reference so
/// the synchronizer keys agree with the interpreter's regardless of
/// whether the value is an object or an array.
unsafe extern "C" fn h_monitor_enter(obj: u64, _b: u64, _c: u64, _d: u64, frame: u64) -> u64 {
    let Some(loader) = threading::jvm_loader() else {
        runtime::set_pending_deopt();
        return 0;
    };
    let _roots = frame_roots(&loader, frame);
    if obj == 0 {
        return throw_java(b"java/lang/NullPointerException", None);
    }
    let value = decode_ref(obj);
    let Some(key) = bytecodeInterpreter::monitorKey(value) else {
        return deopt();
    };
    let tid = threading::current_tid(&loader);
    let acquired = loader
        .synchronizer
        .borrow_mut()
        .try_enter(key as usize, tid);
    if !acquired {
        let monitor = loader.synchronizer.borrow_mut().monitor(key as usize);
        heap::quiesce();
        monitor.enter_blocking(tid);
        heap::unquiesce();
    }
    0
}

unsafe extern "C" fn h_monitor_exit(obj: u64, _b: u64, _c: u64, _d: u64, frame: u64) -> u64 {
    let Some(loader) = threading::jvm_loader() else {
        runtime::set_pending_deopt();
        return 0;
    };
    let _roots = frame_roots(&loader, frame);
    if obj == 0 {
        return throw_java(b"java/lang/NullPointerException", None);
    }
    let value = decode_ref(obj);
    let Some(key) = bytecodeInterpreter::monitorKey(value) else {
        return deopt();
    };
    let tid = threading::current_tid(&loader);
    let result = loader
        .synchronizer
        .borrow_mut()
        .exit(key as usize, tid);
    match result {
        Ok(_) => 0,
        Err(message) => throw_java(
            b"java/lang/IllegalMonitorStateException",
            Some(message),
        ),
    }
}

// ---------------------------------------------------------------------------
// Field / static access.
// ---------------------------------------------------------------------------

/// Shared resolution+access for `getfield`/`putfield`: arg0 is the
/// tagged receiver, arg1 the `StubSite` pointer and (for putfield)
/// arg2 the raw value word.  Mirrors the interpreter's ordering:
/// NPE on null, ICCE on non-object receivers, subclass check against
/// the field owner, then slot resolution and narrowed store.
static PROF_ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
static PROF_GET_FIELD: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static PROF_PUT_FIELD: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static PROF_GET_STATIC: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static PROF_PUT_STATIC: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static PROF_CALL_METHOD: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static PROF_CALL_FAST_HIT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static PROF_INDY: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static PROF_ARR_LOAD: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static PROF_ARR_STORE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static PROF_NEW: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

#[inline]
fn prof_tick(counter: &std::sync::atomic::AtomicU64) {
    let enabled = *PROF_ENABLED.get_or_init(|| {
        let on = std::env::var_os("JVM25_PROF").is_some();
        if on {
            let _ = std::thread::Builder::new()
                .name("jvm25-prof".to_string())
                .spawn(|| {
                    use std::sync::atomic::Ordering::Relaxed;
                    let mut secs = 0u64;
                    let mut prev_att = u64::MAX;
                    loop {
                        std::thread::sleep(std::time::Duration::from_secs(5));
                        secs += 5;
                        let (att, ok, deopt, thr, unsup) = runtime::jit_stats();
                        let epoch = crate::share::oops::methodCounters::compiled_epoch();
                        let (classes, objs) = crate::share::runtime::threading::jvm_loader_ref()
                            .map(|l| (
                                l.classes.try_borrow().map(|c| c.len()).unwrap_or(0),
                                l.obj_len.load(Relaxed),
                            ))
                            .unwrap_or((0, 0));
                        let gc = crate::share::memory::heap::is_gc_pending();
                        eprintln!(
                            "[prof @{}s] jit(att={} ok={} deopt={}) epoch={} cls={} obj={} gc={} call={} fast={} indy={} gf={} pf={} gs={} ps={} al={} as={} new={}",
                            secs,
                            att, ok, deopt, epoch, classes, objs, gc,
                            PROF_CALL_METHOD.load(Relaxed),
                            PROF_CALL_FAST_HIT.load(Relaxed),
                            PROF_INDY.load(Relaxed),
                            PROF_GET_FIELD.load(Relaxed),
                            PROF_PUT_FIELD.load(Relaxed),
                            PROF_GET_STATIC.load(Relaxed),
                            PROF_PUT_STATIC.load(Relaxed),
                            PROF_ARR_LOAD.load(Relaxed),
                            PROF_ARR_STORE.load(Relaxed),
                            PROF_NEW.load(Relaxed),
                        );
                        if att == prev_att {
                            let (icalls, ilast) = crate::share::interpreter::bytecodeInterpreter::interp_prof_snapshot();
                            let comp_act = crate::share::compiler::compileBroker::active_compile_count();
                            let jit_addr = runtime::last_jit_addr();
                            let jit_name = if jit_addr != 0 {
                                crate::share::code::codeCache::CodeCache::global()
                                    .find_nmethod_at_address(jit_addr)
                                    .map(|m| format!("{}.{}", m.method_holder(), m.method_name()))
                                    .unwrap_or_else(|| format!("{jit_addr:#x}"))
                            } else {
                                "none".to_string()
                            };
                            eprintln!("[prof-stall] comp={comp_act} icalls={icalls} interp={ilast} jit={jit_name}");
                            if let Some(stacks) = DEFERRED_THREAD_STACKS.try_lock() {
                                for (idx, st) in stacks.iter().enumerate() {
                                    let lnm = st.last_nm.load(std::sync::atomic::Ordering::Relaxed);
                                    let s1 = st.seq.load(std::sync::atomic::Ordering::Acquire);
                                    let (len, top_frame) = if s1 & 1 == 0 {
                                        let len = unsafe { (&*st.frames.get()).len() };
                                        let tf = unsafe { (&*st.frames.get()).last().map(|f| f.frame).unwrap_or(0) };
                                        (len, tf)
                                    } else {
                                        (0, 0)
                                    };
                                    let nm_name = if lnm != 0 {
                                        crate::share::code::codeCache::CodeCache::global()
                                            .find_nmethod_at_address(lnm)
                                            .map(|m| format!("{}.{}", m.method_holder(), m.method_name()))
                                            .unwrap_or_else(|| format!("{lnm:#x}"))
                                    } else {
                                        "idle".to_string()
                                    };
                                    if lnm != 0 || len > 0 {
                                        eprintln!("[prof-stk] #{idx} depth={len} frame={top_frame:#x} cur={nm_name}");
                                    }
                                }
                            }
                            if let Some(l) = crate::share::runtime::threading::jvm_loader_ref()
                                && let Some(ts) = l.java_threads.try_borrow()
                            {
                                for t in ts.values() {
                                    if t.state != crate::share::runtime::threading::ThreadState::Finished {
                                        eprintln!("[prof-thr] tid={} {:?} wait={:?}", t.tid, t.state, t.waiting_on);
                                    }
                                }
                            }
                        }
                        prev_att = att;
                        let _ = (thr, unsup);
                    }
                });
        }
        on
    });
    if enabled {
        counter.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
}

unsafe extern "C" fn h_get_field(obj: u64, site_ptr: u64, _c: u64, _d: u64, frame: u64) -> u64 {
    prof_tick(&PROF_GET_FIELD);
    instanceFieldAccess(obj, site_ptr, None, frame)
}

unsafe extern "C" fn h_put_field(obj: u64, site_ptr: u64, value: u64, _d: u64, frame: u64) -> u64 {
    prof_tick(&PROF_PUT_FIELD);
    instanceFieldAccess(obj, site_ptr, Some(value), frame)
}

fn instanceFieldAccess(obj: u64, sitePtr: u64, stored: Option<u64>, frame: u64) -> u64 {
    let Some(loader) = loader_or_deopt() else {
        return 0;
    };
    if obj == 0 {
        let _roots = frame_roots(&loader, frame);
        if std::env::var_os("JVM25_FIELD_DEBUG").is_some()
            && let Some((o, n, d)) = site_slices(sitePtr)
        {
            let nm = runtime::current_nmethod();
            let nmo = crate::share::code::codeCache::CodeCache::global()
                .find_nmethod_at_address(nm);
            let who = nmo
                .as_ref()
                .map(|m| {
                    format!(
                        "{}.{}{}",
                        m.method_holder(),
                        m.method_name(),
                        m.method_signature()
                    )
                })
                .unwrap_or_else(|| "?".to_string());
            let pc = unsafe { STUB_CALLER_PC } as usize;
            let bci = nmo
                .as_ref()
                .and_then(|m| m.pc_desc_near(pc))
                .map(|d| d.bci())
                .unwrap_or(-1);
            let mut dump = String::new();
            for i in 0..32usize {
                let a = frame.wrapping_sub(8 + (i as u64) * 8);
                let v = unsafe { (a as *const u64).read_unaligned() };
                if v != 0 {
                    dump.push_str(&format!(" [{}]={:#x}", i, v));
                }
            }
            let mut rbx_v: u64;
            unsafe {
                core::arch::asm!("mov {}, rbx", out(reg) rbx_v);
            }
            eprintln!(
                "[field-npe] {} bci={} pc={:#x} rbx={:#x} {}.{}{} stored={} frame={:#x}{}",
                who,
                bci,
                pc,
                rbx_v,
                String::from_utf8_lossy(o),
                String::from_utf8_lossy(n),
                String::from_utf8_lossy(d),
                stored.is_some(),
                frame,
                dump
            );
        }
        return throw_java(b"java/lang/NullPointerException", None);
    }
    let Value::Object(handle) = decode_ref(obj) else {
        let _roots = frame_roots(&loader, frame);
        return throw_java(
            b"java/lang/IncompatibleClassChangeError",
            Some("Expected object field receiver"),
        );
    };
    if sitePtr == 0 || !crate::share::c1::c1_LIR::is_stub_site(sitePtr) {
        return deopt();
    }
    let site = unsafe { &*(sitePtr as *const StubSite) };
    let (owner, name, descriptor) = unsafe { site.as_slices() };

    // Fast inline-cached field slot index (avoids HashMap + Arc::clone on every getfield/putfield).
    let cached_idx = site.cached_field_index.load(std::sync::atomic::Ordering::Relaxed);
    let index = if cached_idx >= 0 {
        cached_idx as usize
    } else {
        let key = FieldSiteKey::new(10, owner, name, descriptor);
        let cached_field = loader.field_cache.borrow().get(&key).cloned();
        let resolved = match cached_field {
            Some(FieldResolution::Instance(_, index)) => Some(index),
            _ => {
                let _roots = frame_roots(&loader, frame);
                loader.load(owner).ok().and_then(|ownerKlass| {
                    ownerKlass.instanceField(name, descriptor).ok().map(|index| {
                        loader.field_cache.borrow_mut().insert(
                            key,
                            FieldResolution::Instance(std::sync::Arc::clone(&ownerKlass), index),
                        );
                        index
                    })
                })
            }
        };
        let Some(index) = resolved else {
            return deopt();
        };
        if index <= i32::MAX as usize {
            site.cached_field_index
                .store(index as i32, std::sync::atomic::Ordering::Relaxed);
        }
        index
    };

    let cached_klass = site.cached_klass_ptr.load(std::sync::atomic::Ordering::Relaxed);

    if let Some(raw) = stored {
        let Some(obj_ptr) = (unsafe { loader.obj_mut_ptr_unchecked(handle) }) else {
            return deopt();
        };
        let object = unsafe { &mut *obj_ptr };
        let klass_ptr = Arc::as_ptr(&object.klass) as usize;
        if klass_ptr != cached_klass {
            let okey = (owner.as_ptr() as usize, owner.len());
            let memo_hit = object.klass.subclass_memo.borrow().get(&okey).copied();
            let receiver_ok = match memo_hit {
                Some(v) => v,
                None => {
                    let v = SystemDictionary::is_subclass_of(&object.klass, owner);
                    object.klass.subclass_memo.borrow_mut().insert(okey, v);
                    v
                }
            };
            if !receiver_ok {
                let _roots = frame_roots(&loader, frame);
                return throw_java(
                    b"java/lang/IncompatibleClassChangeError",
                    Some("Field receiver class mismatch"),
                );
            }
            site.cached_klass_ptr
                .store(klass_ptr, std::sync::atomic::Ordering::Relaxed);
        }
        let Some(field) = object.fields.get_mut(index) else {
            return deopt();
        };
        *field = raw_to_field_value(raw, descriptor);
        return 0;
    }

    // Read path (`getfield`): lock-free ChunkedArena lookup!
    let value = {
        let Some(obj_ptr) = (unsafe { loader.obj_ptr_unchecked(handle) }) else {
            return deopt();
        };
        let object = unsafe { &*obj_ptr };
        let klass_ptr = Arc::as_ptr(&object.klass) as usize;
        if klass_ptr != cached_klass {
            let okey = (owner.as_ptr() as usize, owner.len());
            let memo_hit = object.klass.subclass_memo.borrow().get(&okey).copied();
            let receiver_ok = match memo_hit {
                Some(v) => v,
                None => {
                    let v = SystemDictionary::is_subclass_of(&object.klass, owner);
                    object.klass.subclass_memo.borrow_mut().insert(okey, v);
                    v
                }
            };
            if !receiver_ok {
                let _roots = frame_roots(&loader, frame);
                return throw_java(
                    b"java/lang/IncompatibleClassChangeError",
                    Some("Field receiver class mismatch"),
                );
            }
            site.cached_klass_ptr
                .store(klass_ptr, std::sync::atomic::Ordering::Relaxed);
        }
        let Some(field) = object.fields.get(index) else {
            return deopt();
        };
        *field
    };
    match value {
        Value::Int(v) => v as u32 as u64,
        Value::Long(v) => v as u64,
        Value::Float(f) => f.to_bits() as u64,
        Value::Double(d) => d.to_bits(),
        _ => {
            if let Some(raw) = encode_ref(&value) {
                return raw;
            }
            let _roots = frame_roots(&loader, frame);
            heap_value_to_raw(&loader, &value).unwrap_or_else(deopt)
        }
    }
}

/// Shared resolution for `getstatic`/`putstatic`: arg0 is the
/// `StubSite` pointer, arg1 (putstatic only) the raw value word.
/// Resolves the actual static-field owner, runs `<clinit>` and then
/// reads/writes the `Share<Value>` cell — the same path the
/// interpreter takes for 0xb2/0xb3.
unsafe fn static_field_access(
    site_ptr: u64,
    value: Option<u64>,
    frame: u64,
    loader: &Arc<ClassLoader<'static>>,
) -> u64 {
    // Fast path: lock-free inline cache on the StubSite itself. Only
    // populated AFTER `initialize_or_fail` has succeeded for `target`, so
    // a cache hit never runs `<clinit>` or triggers GC (unless a String
    // needs materialization on read).
    if site_ptr != 0 && crate::share::c1::c1_LIR::is_stub_site(site_ptr) {
        let site = unsafe { &*(site_ptr as *const StubSite) };
        let cached_idx = site
            .cached_field_index
            .load(std::sync::atomic::Ordering::Acquire);
        if cached_idx >= 0 {
            let cached_klass = site
                .cached_klass_ptr
                .load(std::sync::atomic::Ordering::Relaxed);
            if cached_klass != 0 {
                let target = unsafe { &*(cached_klass as *const crate::share::oops::instanceKlass::InstanceKlass<'static>) };
                if let Some(field_cell) = target.static_fields.get(cached_idx as usize) {
                    let (_, _, descriptor) = unsafe { site.as_slices() };
                    return match value {
                        Some(raw) => {
                            field_cell.set(raw_to_field_value(raw, descriptor));
                            0
                        }
                        None => {
                            let field_value = field_cell.get();
                            if matches!(field_value, Value::String(_) | Value::HostString(_)) {
                                let _roots = frame_roots(loader, frame);
                                match heap_value_to_raw(loader, &field_value) {
                                    Some(raw) => raw,
                                    None => deopt(),
                                }
                            } else {
                                match heap_value_to_raw(loader, &field_value) {
                                    Some(raw) => raw,
                                    None => deopt(),
                                }
                            }
                        }
                    };
                }
            }
        }
    }

    let _roots = frame_roots(loader, frame);
    let Some((owner, name, descriptor)) = site_slices(site_ptr) else {
        return deopt();
    };
    if value.is_none()
        && owner == b"jdk/internal/misc/UnsafeConstants"
        && let Some(v) = crate::share::prims::r#unsafe::Unsafe::platformConstant(name, descriptor)
    {
        return v as u32 as u64;
    }
    // Same site-cache treatment as `instanceFieldAccess`: resolve
    // owner+index once per callsite instead of `load` + `staticFieldOwner`
    // + `staticField` on every access.
    let key = FieldSiteKey::new(11, owner, name, descriptor);
    let cached_field = loader.field_cache.borrow().get(&key).cloned();
    let resolved = match cached_field {
        Some(FieldResolution::Static(target, index)) => Some((target, index)),
        _ => loader.load(owner).ok().and_then(|klass| {
            klass.staticFieldOwner(name, descriptor).ok().and_then(|target| {
                target.staticFieldIndex(name, descriptor).ok().map(|index| {
                    loader.field_cache.borrow_mut().insert(
                        key,
                        FieldResolution::Static(std::sync::Arc::clone(&target), index),
                    );
                    (target, index)
                })
            })
        }),
    };
    let Some((target, index)) = resolved else {
        return deopt();
    };
    let Some(field_cell) = target.static_fields.get(index) else {
        return deopt();
    };
    let failed = initialize_or_fail(loader, &target);
    if failed != 0 {
        return 0;
    }
    // Target is now resolved AND initialized; populate the StubSite inline
    // cache (target stays alive in `loader.classes` for the JVM lifetime).
    if index <= i32::MAX as usize {
        let site = unsafe { &*(site_ptr as *const StubSite) };
        site.cached_klass_ptr.store(
            std::sync::Arc::as_ptr(&target) as usize,
            std::sync::atomic::Ordering::Relaxed,
        );
        site.cached_field_index
            .store(index as i32, std::sync::atomic::Ordering::Release);
    }
    match value {
        Some(raw) => {
            field_cell.set(raw_to_field_value(raw, descriptor));
            0
        }
        None => {
            let field_value = field_cell.get();
            match heap_value_to_raw(loader, &field_value) {
                Some(raw) => raw,
                None => deopt(),
            }
        }
    }
}

unsafe extern "C" fn h_get_static(site_ptr: u64, _b: u64, _c: u64, _d: u64, frame: u64) -> u64 {
    prof_tick(&PROF_GET_STATIC);
    let Some(loader) = loader_or_deopt() else { return 0 };
    unsafe { static_field_access(site_ptr, None, frame, &loader) }
}

unsafe extern "C" fn h_put_static(site_ptr: u64, value: u64, _c: u64, _d: u64, frame: u64) -> u64 {
    prof_tick(&PROF_PUT_STATIC);
    let Some(loader) = loader_or_deopt() else { return 0 };
    unsafe { static_field_access(site_ptr, Some(value), frame, &loader) }
}

// ---------------------------------------------------------------------------
// Allocation.
// ---------------------------------------------------------------------------

/// `new`: arg0 is the `StubSite` carrying the internal class name.
/// Mirrors the interpreter: abstract/interface check, `<clinit>`,
/// `java.lang.ref.Finalizer` registration for finalizable classes.
unsafe extern "C" fn h_ldc(site_ptr: u64, _b: u64, _c: u64, _d: u64, frame: u64) -> u64 {
    if site_ptr != 0 && crate::share::c1::c1_LIR::is_stub_site(site_ptr) {
        let site = unsafe { &*(site_ptr as *const StubSite) };
        let cached = site
            .cached_klass_ptr
            .load(std::sync::atomic::Ordering::Acquire);
        if cached != 0 {
            return cached as u64;
        }
    }
    let Some(loader) = loader_or_deopt() else { return 0 };
    let _roots = frame_roots(&loader, frame);
    let Some((class_or_text, _name, desc)) = site_slices(site_ptr) else {
        return deopt();
    };
    let value = match desc {
        b"Ljava/lang/String;" => {
            let text = String::from_utf8_lossy(class_or_text);
            let stored = loader.storage.alloc_str(&text);
            match crate::share::prims::stringNatives::materialize(
                &loader,
                Value::HostString(stored),
                &mut io::sink(),
                runtime::current_depth() + 1,
            ) {
                Ok(Some(v)) => v,
                Ok(None) => return deopt(),
                Err(error) => {
                    if let Some(handle) = bytecodeInterpreter::throwable_of(&error) {
                        runtime::set_pending_throw(handle);
                        return 0;
                    }
                    return deopt();
                }
            }
        }
        b"Ljava/lang/Class;" => {
            let name = String::from_utf8_lossy(class_or_text);
            let stored = loader.storage.alloc_str(&name);
            match crate::share::prims::classNatives::materialize_class(
                &loader,
                Value::ClassMirror(stored.as_bytes()),
            ) {
                Ok(Some(v)) => v,
                Ok(None) => return deopt(),
                Err(error) => {
                    if let Some(handle) = bytecodeInterpreter::throwable_of(&error) {
                        runtime::set_pending_throw(handle);
                        return 0;
                    }
                    return deopt();
                }
            }
        }
        _ => return deopt(),
    };
    let Some(raw) = encode_ref(&value) else {
        return deopt();
    };
    loader.gc_extra_roots.borrow_mut().push(value);
    if site_ptr != 0 {
        let site = unsafe { &*(site_ptr as *const StubSite) };
        site.cached_klass_ptr
            .store(raw as usize, std::sync::atomic::Ordering::Release);
    }
    raw
}

unsafe extern "C" fn h_new_instance(site_ptr: u64, _b: u64, _c: u64, _d: u64, frame: u64) -> u64 {
    prof_tick(&PROF_NEW);
    let Some(loader) = loader_or_deopt() else { return 0 };
    if site_ptr != 0 && crate::share::c1::c1_LIR::is_stub_site(site_ptr) {
        let site = unsafe { &*(site_ptr as *const StubSite) };
        if site
            .cached_field_index
            .load(std::sync::atomic::Ordering::Acquire)
            == 1
        {
            let ptr = site
                .cached_klass_ptr
                .load(std::sync::atomic::Ordering::Relaxed)
                as *const crate::share::oops::instanceKlass::InstanceKlass<'static>;
            if !ptr.is_null() {
                let _roots = if crate::share::memory::heap::is_gc_pending() {
                    frame_roots(&loader, frame)
                } else {
                    None
                };
                unsafe { std::sync::Arc::increment_strong_count(ptr) };
                let target = unsafe { std::sync::Arc::from_raw(ptr) };
                let object = match InstanceOop::new(target) {
                    Ok(object) => object,
                    Err(_) => return deopt(),
                };
                let handle = loader.alloc_object(object);
                return match encode_ref(&Value::Object(handle)) {
                    Some(raw) => raw,
                    None => deopt(),
                };
            }
        }
    }
    let _roots = frame_roots(&loader, frame);
    let Some((class, _name, _desc)) = site_slices(site_ptr) else {
        return deopt();
    };
    let target = match loader.load(class) {
        Ok(target) => target,
        Err(_) => return deopt(),
    };
    if (target.class.accessFlags & 0x0600) != 0 {
        return throw_java(
            b"java/lang/InstantiationError",
            Some("Cannot instantiate abstract class or interface"),
        );
    }
    let failed = initialize_or_fail(&loader, &target);
    if failed != 0 {
        return 0;
    }
    let needs_finalizer = target.has_finalizer();
    if !needs_finalizer && site_ptr != 0 && crate::share::c1::c1_LIR::is_stub_site(site_ptr) {
        let site = unsafe { &*(site_ptr as *const StubSite) };
        site.cached_klass_ptr.store(
            std::sync::Arc::as_ptr(&target) as usize,
            std::sync::atomic::Ordering::Relaxed,
        );
        site.cached_field_index
            .store(1, std::sync::atomic::Ordering::Release);
    }
    let object = match InstanceOop::new(target.clone()) {
        Ok(object) => object,
        Err(_) => return deopt(),
    };
    let handle = loader.alloc_object(object);
    if needs_finalizer {
        let register = (|| -> io::Result<()> {
            let finalizer = loader.load(b"java/lang/ref/Finalizer")?;
            let mut args = JavaCallArguments::new();
            args.push_oop(Value::Object(handle));
            JavaCalls::call_static(
                &loader,
                &finalizer,
                b"register",
                b"(Ljava/lang/Object;)V",
                &args,
                &mut io::sink(),
            )
            .map(|_| ())
        })();
        if let Err(error) = register {
            if let Some(th) = bytecodeInterpreter::throwable_of(&error) {
                runtime::set_pending_throw(th);
            } else {
                runtime::set_pending_deopt();
            }
            return 0;
        }
    }
    match encode_ref(&Value::Object(handle)) {
        Some(raw) => raw,
        None => deopt(),
    }
}

/// `newarray`: arg0 is the length, arg1 the JVM element-type code
/// (4=boolean .. 11=long, matching `TypeArrayOop::new`).
unsafe extern "C" fn h_new_array(len: u64, kind: u64, _c: u64, _d: u64, frame: u64) -> u64 {
    let Some(loader) = loader_or_deopt() else { return 0 };
    let _roots = if crate::share::memory::heap::is_gc_pending() {
        frame_roots(&loader, frame)
    } else {
        None
    };
    let length = len as u32 as i32;
    match ArrayKlass::primitive(&loader, kind as u8, length) {
        Ok(value) => match encode_ref(&value) {
            Some(raw) => raw,
            None => deopt(),
        },
        Err(error) => alloc_error(&error),
    }
}

/// `anewarray`: arg0 is the `StubSite` carrying the component class
/// name, arg1 the length.
unsafe extern "C" fn h_anew_array(site_ptr: u64, len: u64, _c: u64, _d: u64, frame: u64) -> u64 {
    let Some(loader) = loader_or_deopt() else { return 0 };
    let _roots = if crate::share::memory::heap::is_gc_pending() {
        frame_roots(&loader, frame)
    } else {
        None
    };
    let Some((component, _name, _desc)) = site_slices(site_ptr) else {
        return deopt();
    };
    if component.is_empty() {
        return deopt();
    }
    let length = len as u32 as i32;
    match ArrayKlass::reference(&loader, component, length) {
        Ok(value) => match encode_ref(&value) {
            Some(raw) => raw,
            None => deopt(),
        },
        Err(error) => alloc_error(&error),
    }
}

/// `multianewarray` needs a variable-length dimension list the
/// four-register convention cannot carry; the graph builder already
/// rejects the opcode, so this stays an uncommon trap.
unsafe extern "C" fn h_multianew_array(_a: u64, _b: u64, _c: u64, _d: u64, _f: u64) -> u64 {
    runtime::set_pending_deopt();
    0
}

// ---------------------------------------------------------------------------
// Casts / type checks.
// ---------------------------------------------------------------------------

/// `checkcast`: arg0 tagged value, arg1 `StubSite` with the target
/// class.  Null passes through unchanged; `referenceAssignable`
/// decides compatibility exactly like the interpreter.
unsafe extern "C" fn h_check_cast(value: u64, site_ptr: u64, _c: u64, _d: u64, frame: u64) -> u64 {
    if value == 0 {
        return 0;
    }
    let Some(loader) = loader_or_deopt() else { return 0 };
    let Some((target, _name, _desc)) = site_slices(site_ptr) else {
        return deopt();
    };
    let v = decode_ref(value);
    match loader.referenceAssignable(v, target) {
        Ok(true) => value,
        Ok(false) => {
            let _roots = frame_roots(&loader, frame);
            throw_java(
                b"java/lang/ClassCastException",
                Some(&format!(
                    "cannot cast to {}",
                    String::from_utf8_lossy(target).replace('/', ".")
                )),
            )
        }
        Err(_) => deopt(),
    }
}

/// `instanceof`: arg0 tagged value, arg1 `StubSite`; returns 0/1.
unsafe extern "C" fn h_instance_of(value: u64, site_ptr: u64, _c: u64, _d: u64, _frame: u64) -> u64 {
    if value == 0 {
        return 0;
    }
    let Some(loader) = loader_or_deopt() else { return 0 };
    let Some((target, _name, _desc)) = site_slices(site_ptr) else {
        return deopt();
    };
    let v = decode_ref(value);
    match loader.referenceAssignable(v, target) {
        Ok(assignable) => u64::from(assignable),
        Err(_) => deopt(),
    }
}

unsafe extern "C" fn h_unresolved_field(_a: u64, _b: u64, _c: u64, _d: u64, _f: u64) -> u64 {
    runtime::set_pending_deopt();
    0
}

unsafe extern "C" fn h_unresolved_call(a: u64, b: u64, c: u64, d: u64, f: u64) -> u64 {
    unsafe { h_call_method(a, b, c, d, f) }
}

/// `InvokeDynamic`: arg0 `StubSite` carrying the caller class name in
/// `class` and the call-site name/descriptor in `name`/`desc`, arg1 a
/// pointer to the marshalled argument words, arg2 the argument count,
/// arg3 the constant-pool index of the `InvokeDynamic` entry (which
/// carries the bootstrap-method attribute index), arg4 the frame.
/// Shares `invokeDynamic::dispatch` with the interpreter's `0xba` arm.
unsafe extern "C" fn h_invoke_dynamic(
    site_ptr: u64,
    args_ptr: u64,
    n_args: u64,
    cp_index: u64,
    frame: u64,
) -> u64 {
    prof_tick(&PROF_INDY);
    let Some(loader) = loader_or_deopt() else { return 0 };
    if cp_index > u16::MAX as u64 {
        return deopt();
    }
    let Some((owner, name, descriptor)) = site_slices(site_ptr) else {
        return deopt();
    };
    let n = n_args as usize;
    if n > MAX_CALL_ARGS || (n > 0 && args_ptr == 0) {
        return deopt();
    }
    #[derive(Clone)]
    struct IndyCacheEntry {
        site: u64,
        cp_index: u16,
        param_count: u8,
        params: [runtime::SlotKind; MAX_CALL_ARGS],
        caller: Arc<crate::share::oops::instanceKlass::InstanceKlass<'static>>,
        bs_info: crate::share::interpreter::bootstrapInfo::BootstrapInfo,
    }
    thread_local! {
        static INDY_CACHE: std::cell::RefCell<Vec<Option<IndyCacheEntry>>> =
            std::cell::RefCell::new(vec![None; 256]);
    }
    let indy_slot = (((site_ptr >> 4) as usize) ^ (cp_index as usize)) & 255;
    let cached = INDY_CACHE.with(|cache| {
        let arr = cache.borrow();
        arr[indy_slot].as_ref().and_then(|e| {
            if e.site == site_ptr && e.cp_index == cp_index as u16 {
                Some(e.clone())
            } else {
                None
            }
        })
    });
    let entry = if let Some(entry) = cached {
        if entry.param_count as usize != n {
            return deopt();
        }
        entry
    } else {
        let Some(sig) = runtime::parse_signature(descriptor, true) else {
            return deopt();
        };
        let p = sig.params();
        if p.len() != n || p.len() > MAX_CALL_ARGS {
            return deopt();
        }
        let mut params = [runtime::SlotKind::Void; MAX_CALL_ARGS];
        params[..p.len()].copy_from_slice(p);
        let caller = match loader.load(owner) {
            Ok(klass) => klass,
            Err(_) => return deopt(),
        };
        let bs_info = (|| {
            let Constant::InvokeDynamic(bsm_attr_idx, _) =
                caller.constant(cp_index as u16).ok()?
            else {
                return None;
            };
            LinkResolver::resolve_invokedynamic(
                &loader,
                &caller,
                *bsm_attr_idx,
                name,
                descriptor,
            )
            .ok()
        })();
        let Some(bs_info) = bs_info else {
            return deopt();
        };
        let entry = IndyCacheEntry {
            site: site_ptr,
            cp_index: cp_index as u16,
            param_count: p.len() as u8,
            params,
            caller,
            bs_info,
        };
        INDY_CACHE.with(|cache| {
            cache.borrow_mut()[indy_slot] = Some(entry.clone());
        });
        entry
    };

    let raw_args = if n == 0 {
        &[][..]
    } else {
        unsafe { std::slice::from_raw_parts(args_ptr as *const u64, n) }
    };
    let mut values_buf = [Value::Null; MAX_CALL_ARGS];
    for (index, &kind) in entry.params[..n].iter().enumerate() {
        let raw = raw_args[index];
        let value = match kind {
            runtime::SlotKind::Int32 => Value::Int(raw as u32 as i32),
            runtime::SlotKind::Int64 => Value::Long(raw as i64),
            runtime::SlotKind::Float32 => Value::Float(f32::from_bits(raw as u32)),
            runtime::SlotKind::Float64 => Value::Double(f64::from_bits(raw)),
            runtime::SlotKind::Ref => decode_ref(raw),
            runtime::SlotKind::Void => return deopt(),
        };
        values_buf[index] = value;
    }
    let _deferred_roots =
        DeferredFrameGuard::enter(frame, runtime::current_frame_qwords(), args_ptr, n);
    let depth = runtime::current_depth();
    match crate::share::interpreter::invokeDynamic::dispatch(
        &loader,
        &entry.caller,
        &entry.bs_info,
        name,
        descriptor,
        &values_buf[..n],
        &mut io::sink(),
        depth,
    ) {
        Ok(Some(value)) => call_result_raw(&loader, &value),
        Ok(None) => 0,
        Err(error) => {
            if let Some(handle) = bytecodeInterpreter::throwable_of(&error) {
                runtime::set_pending_throw(handle);
                return 0;
            }
            deopt()
        }
    }
}

/// `ExcCheck`: called by C2 code right after a *non-unwinding* stub
/// call that may have recorded a pending outcome.  Consumes the
/// channel and reports:
///   - 0: nothing pending — execution continues normally.
///   - a value >= 2: a throwable was thrown; the low result is
///     `tagged_ref + 1`, so JIT code subtracts one to recover the
///     `encode_ref` word for `Value::Object(handle)` (tag 0,
///     slot = handle + 1).
/// A pending deopt is re-armed and reported as 0: the trampoline's
/// flow check then unwinds the frame exactly like an unwinding
/// stub call would have, so JIT code never observes it.
unsafe extern "C" fn h_exc_check(_a: u64, _b: u64, _c: u64, _d: u64, _f: u64) -> u64 {
    match runtime::take_pending() {
        runtime::Pending::None => 0,
        runtime::Pending::Deoptimize => {
            runtime::set_pending_deopt();
            0
        }
        runtime::Pending::Thrown(handle) => (handle as u64) + 2,
    }
}

/// `RethrowExc`: called by C2 typed-catch dispatch when the thrown
/// object matches no covering handler.  Re-arms `Pending::Thrown`
/// with the tagged reference and returns; the unwinding trampoline
/// then escapes to `invoke_raw`, which reports `CompiledResult::Thrown`
/// exactly like an unwinding stub escape.
unsafe extern "C" fn h_rethrow_exc(value: u64, _b: u64, _c: u64, _d: u64, frame: u64) -> u64 {
    let Some(loader) = loader_or_deopt() else { return 0 };
    let _roots = frame_roots(&loader, frame);
    match decode_ref(value) {
        Value::Object(handle) => {
            runtime::set_pending_throw(handle);
            0
        }
        _ => deopt(),
    }
}

// ---------------------------------------------------------------------------
// Array operations.
// ---------------------------------------------------------------------------

/// `arraylength`: arg0 tagged array reference.
unsafe extern "C" fn h_array_length(array: u64, _b: u64, _c: u64, _d: u64, frame: u64) -> u64 {
    let Some(loader) = loader_or_deopt() else { return 0 };
    if array == 0 {
        let _roots = frame_roots(&loader, frame);
        return throw_java(b"java/lang/NullPointerException", None);
    }
    match decode_ref(array) {
        Value::PrimitiveArray(handle) => {
            match unsafe { loader.arr_ptr_unchecked(handle) } {
                Some(p) => unsafe { (*p).len() as u64 },
                None => deopt(),
            }
        }
        Value::ObjectArray(handle) => {
            match unsafe { loader.obj_arr_ptr_unchecked(handle) } {
                Some(p) => unsafe { (*p).len() as u64 },
                None => deopt(),
            }
        }
        _ => {
            let _roots = frame_roots(&loader, frame);
            throw_java(
                b"java/lang/IncompatibleClassChangeError",
                Some("arraylength on non-array"),
            )
        }
    }
}

fn index_out_of_bounds() -> u64 {
    if trace_array_bounds() {
        eprintln!("[oob] index_out_of_bounds");
    }
    throw_java(b"java/lang/ArrayIndexOutOfBoundsException", None)
}

fn trace_array_bounds() -> bool {
    static TRACE_BOUNDS: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *TRACE_BOUNDS.get_or_init(|| std::env::var_os("JVM25_JIT_OOB").is_some())
}

/// `*aload`: args are (array, index, kind).  kind 12 selects the
/// object-array path (`aaload`); every other code is a
/// `TypeArrayOop::load` element kind.
unsafe extern "C" fn h_array_load(array: u64, index: u64, kind: u64, _d: u64, frame: u64) -> u64 {
    prof_tick(&PROF_ARR_LOAD);
    let Some(loader) = loader_or_deopt() else { return 0 };
    if array == 0 {
        let _roots = frame_roots(&loader, frame);
        return throw_java(b"java/lang/NullPointerException", None);
    }
    let idx = index as u32 as i32 as usize;
    if kind == 12 {
        let handle = match decode_ref(array) {
            Value::ObjectArray(handle) => handle,
            _ => {
                let _roots = frame_roots(&loader, frame);
                return throw_java(b"java/lang/NullPointerException", None);
            }
        };
        // The borrow must end before any throwing helper runs:
        // `throw_java` materializes the exception through the
        // interpreter, which allocates object arrays.
        enum Load {
            Value(Value<'static>),
            Oob,
            Deopt,
        }
        let loaded = match unsafe { loader.obj_arr_ptr_unchecked(handle) } {
            Some(p) => {
                let a = unsafe { &*p };
                if idx >= a.len() && trace_array_bounds() {
                    eprintln!("[objload-oob] idx={idx} len={} frame={frame:#x}", a.len());
                }
                match a.get(idx) {
                    Ok(value) => Load::Value(value),
                    Err(_) => Load::Oob,
                }
            }
            None => Load::Deopt,
        };
        return match loaded {
            Load::Value(value) => {
                if let Some(raw) = encode_ref(&value) {
                    return raw;
                }
                let _roots = frame_roots(&loader, frame);
                match heap_value_to_raw(&loader, &value) {
                    Some(raw) => raw,
                    None => deopt(),
                }
            }
            Load::Oob => {
                let _roots = frame_roots(&loader, frame);
                index_out_of_bounds()
            }
            Load::Deopt => deopt(),
        };
    }
    let handle = match decode_ref(array) {
        Value::PrimitiveArray(handle) => handle,
        _ => {
            let _roots = frame_roots(&loader, frame);
            return throw_java(b"java/lang/NullPointerException", None);
        }
    };
    enum Load {
        Element(Element),
        Oob,
        Deopt,
    }
    let loaded = {
        let Some(p) = (unsafe { loader.arr_ptr_unchecked(handle) }) else {
            return deopt();
        };
        let a = unsafe { &*p };
        if idx >= a.len() && trace_array_bounds() {
            eprintln!("[arrayload-oob] idx={idx} len={} kind={kind} frame={frame:#x}", a.len());
        }
        match a.load(kind as u8, idx) {
            Ok(element) => Load::Element(element),
            Err(error) if error.to_string().contains("bounds") => Load::Oob,
            Err(_) => Load::Deopt,
        }
    };
    match loaded {
        Load::Element(element) => match element {
            Element::Int(v) => v as u32 as u64,
            Element::Long(v) => v as u64,
            Element::Float(f) => f.to_bits() as u64,
            Element::Double(d) => d.to_bits(),
        },
        Load::Oob => {
            let _roots = frame_roots(&loader, frame);
            index_out_of_bounds()
        }
        Load::Deopt => deopt(),
    }
}

/// `*astore`: args are (array, index, value, kind).  kind 12 is the
/// object-array path with the `referenceAssignable` store check;
/// other codes store through `TypeArrayOop::store`.
unsafe extern "C" fn h_array_store(
    array: u64,
    index: u64,
    value: u64,
    kind: u64,
    frame: u64,
) -> u64 {
    prof_tick(&PROF_ARR_STORE);
    let Some(loader) = loader_or_deopt() else { return 0 };
    if array == 0 {
        let _roots = frame_roots(&loader, frame);
        return throw_java(b"java/lang/NullPointerException", None);
    }
    let idx = index as u32 as i32 as usize;
    if kind == 12 {
        let handle = match decode_ref(array) {
            Value::ObjectArray(handle) => handle,
            _ => {
                let _roots = frame_roots(&loader, frame);
                return throw_java(b"java/lang/NullPointerException", None);
            }
        };
        let stored = decode_ref(value);
        // Borrows end before throwing helpers run: `throw_java`
        // materializes the exception through the interpreter, which
        // allocates object arrays.
        enum Probe {
            Component(&'static [u8]),
            Oob,
            Deopt,
        }
        let probe = match unsafe { loader.obj_arr_ptr_unchecked(handle) } {
            Some(p) => {
                let a = unsafe { &*p };
                if idx >= a.len() && trace_array_bounds() {
                    eprintln!("[objstore-oob] idx={idx} len={} frame={frame:#x}", a.len());
                }
                match a.get(idx) {
                    Ok(_) => Probe::Component(a.component),
                    Err(_) => Probe::Oob,
                }
            }
            None => Probe::Deopt,
        };
        let component = match probe {
            Probe::Component(component) => component,
            Probe::Oob => {
                let _roots = frame_roots(&loader, frame);
                return index_out_of_bounds();
            }
            Probe::Deopt => return deopt(),
        };
        match loader.referenceAssignable(stored, component) {
            Ok(true) => {}
            Ok(false) => {
                let _roots = frame_roots(&loader, frame);
                return throw_java(b"java/lang/ArrayStoreException", None);
            }
            Err(_) => return deopt(),
        }
        let stored_ok = match unsafe { loader.obj_arr_mut_ptr_unchecked(handle) } {
            Some(p) => unsafe { &mut *p }.set(idx, stored).is_ok(),
            None => false,
        };
        if !stored_ok {
            return deopt();
        }
        return 0;
    }
    let handle = match decode_ref(array) {
        Value::PrimitiveArray(handle) => handle,
        _ => {
            let _roots = frame_roots(&loader, frame);
            return throw_java(b"java/lang/NullPointerException", None);
        }
    };
    let element = match kind {
        1 => Element::Long(value as i64),
        2 => Element::Float(f32::from_bits(value as u32)),
        3 => Element::Double(f64::from_bits(value)),
        _ => Element::Int(value as u32 as i32),
    };
    enum Store {
        Ok,
        Oob,
        Deopt,
    }
    let stored = match unsafe { loader.arr_mut_ptr_unchecked(handle) } {
        Some(p) => match unsafe { &mut *p }.store(kind as u8, idx, element) {
            Ok(()) => Store::Ok,
            Err(error) if error.to_string().contains("bounds") => Store::Oob,
            Err(_) => Store::Deopt,
        },
        None => Store::Deopt,
    };
    match stored {
        Store::Ok => 0,
        Store::Oob => {
            let _roots = frame_roots(&loader, frame);
            index_out_of_bounds()
        }
        Store::Deopt => deopt(),
    }
}

// ---------------------------------------------------------------------------
// Floating-point remainder / conversions (SharedRuntime math intrinsics).
// ---------------------------------------------------------------------------

/// `frem`/`drem`: arg0/arg1 carry the raw operand bit patterns (the f32
/// payload sits in the low 32 bits when kind == 0), arg2 selects single
/// (`0`) or double (`1`) precision.  Java remainder is fmod plus the
/// Win64 infinity rule — `sharedRuntime::{frem,drem}` implement it
/// exactly.
unsafe extern "C" fn h_float_rem(a: u64, b: u64, kind: u64, _d: u64, _frame: u64) -> u64 {
    use crate::share::runtime::sharedRuntime;
    if kind == 0 {
        sharedRuntime::frem(f32::from_bits(a as u32), f32::from_bits(b as u32)).to_bits() as u64
    } else {
        sharedRuntime::drem(f64::from_bits(a), f64::from_bits(b)).to_bits()
    }
}

/// `f2i`/`f2l`/`d2i`/`d2l`: arg0 carries the source bit pattern, arg2
/// selects the conversion (0 = F2I, 1 = F2L, 2 = D2I, 3 = D2L).  The
/// sharedRuntime helpers implement the Java rules (NaN -> 0, saturate
/// on overflow, round toward zero) that a raw `cvttss2si` does not, so
/// the result goes out in rax as a plain GP word.
unsafe extern "C" fn h_float_convert(value: u64, _b: u64, kind: u64, _d: u64, _frame: u64) -> u64 {
    use crate::share::runtime::sharedRuntime;
    match kind {
        0 => u64::from(sharedRuntime::f2i(f32::from_bits(value as u32)) as u32),
        1 => sharedRuntime::f2l(f32::from_bits(value as u32)) as u64,
        2 => u64::from(sharedRuntime::d2i(f64::from_bits(value)) as u32),
        _ => sharedRuntime::d2l(f64::from_bits(value)) as u64,
    }
}

// ---------------------------------------------------------------------------
// Method calls (HotSpot `call`/`stub` analogue).
// ---------------------------------------------------------------------------

/// Upper bound on flattened call arguments the CallMethod stub
/// marshals through its stack argument block.
const MAX_CALL_ARGS: usize = 64;

/// Access flags of the resolved method, found by scanning the holder
/// hierarchy exactly like the interpreter's `methodAccessFlags`.
/// Converts an interpreter `Value` produced by a callee back into the
/// raw word the JIT destination slot expects.
fn call_result_raw(loader: &ClassLoader<'static>, value: &Value<'static>) -> u64 {
    match heap_value_to_raw(loader, value) {
        Some(raw) => raw,
        None => deopt(),
    }
}

/// Receiver-class lookup for virtual/interface dispatch, mirroring the
/// interpreter: objects expose their klass, arrays expose
/// `java.lang.Object`, null receivers raise NPE and anything else is
/// an ICCE.  Returns the raw handler result (0 on success paths that
/// already recorded a pending outcome).
fn receiver_klass(
    loader: &Arc<ClassLoader<'static>>,
    receiver: Value<'static>,
) -> Result<Arc<InstanceKlass<'static>>, u64> {
    match receiver {
        Value::Null => Err(throw_java(b"java/lang/NullPointerException", None)),
        Value::Object(handle) => {
            let objects = loader.borrow_objects();
            match objects.get(handle) {
                Some(object) => Ok(Arc::clone(&object.klass)),
                None => Err(deopt()),
            }
        }
        Value::PrimitiveArray(_) | Value::ObjectArray(_) => match loader.load(b"java/lang/Object") {
            Ok(klass) => Ok(klass),
            Err(_) => Err(deopt()),
        },
        _ => Err(throw_java(
            b"java/lang/IncompatibleClassChangeError",
            Some("Expected object receiver"),
        )),
    }
}

/// `CallMethod`: the generic invoke stub.  rcx is the leaked `StubSite`
/// (owner class / method name / descriptor), rdx points at the
/// caller-built array of raw argument words (receiver first for
/// instance methods), r8 is the word count and r9 the invoke opcode.
/// The handler resolves the target through `LinkResolver`, runs the
/// installed nmethod via `try_invoke` when one exists and otherwise
/// executes the method in `bytecodeInterpreter` — the same dispatch
/// the interpreter performs for `invoke*` bytecodes.
unsafe extern "C" fn h_call_method(
    site_ptr: u64,
    args_ptr: u64,
    n_args: u64,
    opcode: u64,
    frame: u64,
) -> u64 {
    prof_tick(&PROF_CALL_METHOD);
    let Some(loader) = loader_or_deopt() else { return 0 };
    // Every JIT-originated Java call funnels here; compiled callees can
    // recurse nmethod->stub->nmethod without ever reaching the
    // interpreter's SOE guard, so enforce the native stack limit at the
    // call boundary itself.
    if threading::stack_near_overflow() {
        return throw_java(b"java/lang/StackOverflowError", None);
    }
    let Some((owner, name, descriptor)) = site_slices(site_ptr) else {
        return deopt();
    };
    {
        static JIT_TRACE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        if *JIT_TRACE.get_or_init(|| std::env::var_os("JVM25_JIT_TRACE").is_some()) {
            static SEEN: std::sync::OnceLock<std::sync::Mutex<std::collections::HashSet<u64>>> =
                std::sync::OnceLock::new();
            let seen = SEEN.get_or_init(|| std::sync::Mutex::new(std::collections::HashSet::new()));
            if seen.lock().map(|mut s| s.insert(site_ptr ^ opcode)).unwrap_or(false) {
                eprintln!(
                    "[callmethod-site] site={site_ptr:#x} op={:#x} {}.{}{}",
                    opcode as u8,
                    String::from_utf8_lossy(owner),
                    String::from_utf8_lossy(name),
                    String::from_utf8_lossy(descriptor)
                );
            }
        }
    }
    let op = opcode as u8;
    if !(0xb6..=0xb9).contains(&op) {
        return deopt();
    }
    let is_static = op == 0xb8;
    let n = n_args as usize;
    if n > MAX_CALL_ARGS {
        return deopt();
    }
    // Thread-local direct-mapped signature cache keyed by `(site_ptr, is_static)`
    // avoids re-parsing the JVM descriptor and allocating a Vec on every call.
    #[derive(Clone, Copy)]
    struct CachedSig {
        site: u64,
        is_static: bool,
        ret: runtime::SlotKind,
        param_count: u8,
        params: [runtime::SlotKind; MAX_CALL_ARGS],
    }
    thread_local! {
        static SIG_CACHE: std::cell::RefCell<[CachedSig; 256]> = const {
            std::cell::RefCell::new([CachedSig {
                site: 0,
                is_static: false,
                ret: runtime::SlotKind::Void,
                param_count: 0,
                params: [runtime::SlotKind::Void; MAX_CALL_ARGS],
            }; 256])
        };
    }
    let sig_slot = ((site_ptr >> 4) as usize) & 255;
    let cached_sig = SIG_CACHE.with(|cache| {
        let mut arr = cache.borrow_mut();
        let entry = &mut arr[sig_slot];
        if entry.site == site_ptr && entry.is_static == is_static {
            return Some(*entry);
        }
        let parsed = runtime::parse_signature(descriptor, is_static)?;
        let p = parsed.params();
        if p.len() > MAX_CALL_ARGS {
            return None;
        }
        let mut params = [runtime::SlotKind::Void; MAX_CALL_ARGS];
        params[..p.len()].copy_from_slice(p);
        let next = CachedSig {
            site: site_ptr,
            is_static,
            ret: parsed.ret,
            param_count: p.len() as u8,
            params,
        };
        *entry = next;
        Some(next)
    });
    let Some(sig) = cached_sig else {
        return deopt();
    };
    let expected = (sig.param_count as usize) + usize::from(!sig.is_static);
    if expected != n || (n > 0 && args_ptr == 0) {
        if std::env::var_os("JVM25_JIT_DEBUG").is_some() {
            eprintln!("[callmethod] arity mismatch n={n} expected={expected} args_ptr={args_ptr:#x}");
        }
        return deopt();
    }
    let raw_args = if n == 0 {
        &[][..]
    } else {
        unsafe { std::slice::from_raw_parts(args_ptr as *const u64, n) }
    };
    // Defer JIT frame + call-arg root scanning to actual GC collections:
    // pushes 4 machine words into a thread-local vector (0 stack scans and
    // 0 global mutex locks on normal calls).
    let _deferred_roots = DeferredFrameGuard::enter(frame, runtime::current_frame_qwords(), args_ptr, n);
    let callerDepth = runtime::current_depth();

    // Thread-local monomorphic callsite cache for all opcodes (0xb6..=0xb9)
    // when the resolved target is an initialized, non-intrinsic, non-native,
    // non-synchronized compiled method without catch handlers.
    #[derive(Clone, Copy)]
    struct CallFastEntry {
        site: u64,
        klass_ptr: usize,
        epoch: u64,
        compiled_addr: usize,
        frame_qwords: usize,
    }
    thread_local! {
        static CALL_FAST_CACHE: std::cell::RefCell<[CallFastEntry; 256]> = const {
            std::cell::RefCell::new([CallFastEntry {
                site: 0,
                klass_ptr: 0,
                epoch: 0,
                compiled_addr: 0,
                frame_qwords: 0,
            }; 256])
        };
    }
    let fast_klass_ptr: Option<usize> = match op {
        0xb7 | 0xb8 => Some(0),
        0xb6 | 0xb9 => match raw_args.first().copied().map(decode_ref) {
            Some(Value::Object(h)) => unsafe { loader.obj_ptr_unchecked(h) }
                .map(|p| std::sync::Arc::as_ptr(&unsafe { &*p }.klass) as usize),
            _ => None,
        },
        _ => None,
    };
    if let Some(kptr) = fast_klass_ptr {
        let epoch = crate::share::oops::methodCounters::compiled_epoch();
        let slot = (((site_ptr >> 4) as usize) ^ (kptr >> 4)) & 255;
        let hit = CALL_FAST_CACHE.with(|c| {
            let e = c.borrow()[slot];
            if e.site == site_ptr && e.klass_ptr == kptr && e.epoch == epoch && e.compiled_addr != 0 {
                Some((e.compiled_addr, e.frame_qwords))
            } else {
                None
            }
        });
        if let Some((compiled_addr, callee_fq)) = hit {
            prof_tick(&PROF_CALL_FAST_HIT);
            if !is_static && raw_args.first().copied().unwrap_or(0) == 0 {
                return throw_java(b"java/lang/NullPointerException", None);
            }
            let mut regs = [0u64; 4];
            let mut xmm = [0u64; 4];
            let mut stack_buf = [0u64; MAX_CALL_ARGS];
            let mut arg_index = 0usize;
            let mut raw_i = 0usize;
            if !sig.is_static {
                regs[0] = raw_args[0];
                arg_index = 1;
                raw_i = 1;
            }
            let mut pack_ok = true;
            for &kind in &sig.params[..sig.param_count as usize] {
                let bits = raw_args[raw_i];
                raw_i += 1;
                if arg_index < 4 {
                    if matches!(kind, runtime::SlotKind::Float32 | runtime::SlotKind::Float64) {
                        xmm[arg_index] = bits;
                    } else {
                        regs[arg_index] = bits;
                    }
                } else {
                    let s = arg_index - 4;
                    if s >= stack_buf.len() {
                        pack_ok = false;
                        break;
                    }
                    stack_buf[s] = bits;
                }
                arg_index += 1;
            }
            if pack_ok {
                let nstack = arg_index.saturating_sub(4);
                let ret_is_xmm = matches!(
                    sig.ret,
                    runtime::SlotKind::Float32 | runtime::SlotKind::Float64
                );
                if let Ok(res) = unsafe {
                    runtime::invoke_jit_raw(
                        compiled_addr,
                        regs,
                        xmm,
                        stack_buf.as_ptr(),
                        nstack,
                        callee_fq,
                        callerDepth + 1,
                        ret_is_xmm,
                    )
                } {
                    return match sig.ret {
                        runtime::SlotKind::Void => 0,
                        runtime::SlotKind::Float32 => res & 0xFFFF_FFFF,
                        _ => res,
                    };
                }
            }
            CALL_FAST_CACHE.with(|c| c.borrow_mut()[slot].compiled_addr = 0);
        }
    }

    // Stack-allocated argument array — zero heap allocation per call.
    let mut values_buf = [Value::Null; MAX_CALL_ARGS];
    let mut index = 0usize;
    if !sig.is_static {
        values_buf[0] = decode_ref(raw_args[0]);
        index = 1;
    }
    for &kind in &sig.params[..sig.param_count as usize] {
        let raw = raw_args[index];
        let value = match kind {
            runtime::SlotKind::Int32 => Value::Int(raw as u32 as i32),
            runtime::SlotKind::Int64 => Value::Long(raw as i64),
            runtime::SlotKind::Float32 => Value::Float(f32::from_bits(raw as u32)),
            runtime::SlotKind::Float64 => Value::Double(f64::from_bits(raw)),
            runtime::SlotKind::Ref => decode_ref(raw),
            runtime::SlotKind::Void => return deopt(),
        };
        values_buf[index] = value;
        index += 1;
    }
    let values = &values_buf[..n];

    let dispatched = (|| {
        use crate::share::prims::{classNatives, jdkIntrinsics, nativeLookup, stringNatives};

        if is_static {
            if let Some(value) = jdkIntrinsics::invoke(&loader, owner, name, descriptor, values)? {
                return Ok(Some(Some(value)));
            }
            nativeLookup::invokeStatic(&loader, owner, name, descriptor, values, &mut io::sink(), callerDepth)
        } else {
            if op == 0xb6 && owner == b"java/lang/Class"
                && let Some(value) = classNatives::invoke(&loader, name, descriptor, values)?
            {
                return Ok(Some(Some(value)));
            }
            if matches!(op, 0xb6 | 0xb9)
                && let Some(value) = stringNatives::invokeVirtual(&loader, owner, name, descriptor, values)?
            {
                return Ok(Some(value));
            }
            nativeLookup::invokeInstance(&loader, owner, name, descriptor, values, &mut io::sink(), callerDepth)
        }
    })();
    match dispatched {
        Ok(Some(value)) => return value.map_or(0, |value| call_result_raw(&loader, &value)),
        Ok(None) => {}
        Err(error) => {
            if let Some(handle) = bytecodeInterpreter::throwable_of(&error) {
                runtime::set_pending_throw(handle);
                return 0;
            }
            return deopt();
        }
    }
    let depth = callerDepth + 1;
    // Virtual/interface dispatch needs the receiver's runtime class;
    // resolve it up front so its NPE/ICCE outcomes propagate directly.
    let object_klass = if matches!(op, 0xb6 | 0xb9) {
        let receiver = values.first().copied().unwrap_or(Value::Null);
        match receiver_klass(&loader, receiver) {
            Ok(klass) => Some(klass),
            Err(raw) => return raw,
        }
    } else {
        None
    };
    let resolved = (|| {
        let dispatchClass = match object_klass {
            Some(klass) => klass,
            None => loader.load(owner)?,
        };
        let key = CallSiteKey::new(op - 0xb6, &dispatchClass, owner, name, descriptor);
        bytecodeInterpreter::cachedCall(&loader, key, name, descriptor, || match op {
            0xb8 => LinkResolver::resolve_static_call(&dispatchClass, name, descriptor),
            0xb7 => LinkResolver::resolve_special_call(&dispatchClass, name, descriptor),
            0xb9 => {
                if !SystemDictionary::implements_interface(&dispatchClass, owner) {
                    return Err(io::Error::other(
                        "IncompatibleClassChangeError: receiver does not implement interface",
                    ));
                }
                LinkResolver::resolve_interface_call(&dispatchClass, owner, name, descriptor)
            }
            0xb6 => match loader.load(owner) {
                Ok(ownerKlass) => LinkResolver::resolve_virtual_call_scoped(
                    &dispatchClass,
                    &ownerKlass,
                    name,
                    descriptor,
                ),
                Err(_) => LinkResolver::resolve_virtual_call(&dispatchClass, name, descriptor),
            },
            _ => unreachable!(),
        })
    })();
    let (target, code, flags) = match resolved {
        Ok(resolved) => resolved,
        Err(error) => {
            if std::env::var_os("JVM25_JIT_DEBUG").is_some() {
                eprintln!("[callmethod] resolve failed: {error}");
            }
            return if let Some(handle) = bytecodeInterpreter::throwable_of(&error) {
                runtime::set_pending_throw(handle);
                0
            } else {
                deopt()
            };
        }
    };
    if let Err(error) = bytecodeInterpreter::initialize(&loader, target.as_ref(), &mut io::sink(), depth) {
        if std::env::var_os("JVM25_JIT_DEBUG").is_some() {
            eprintln!("[callmethod] initialize failed: {error}");
        }
        return if let Some(handle) = bytecodeInterpreter::throwable_of(&error) {
            runtime::set_pending_throw(handle);
            0
        } else {
            deopt()
        };
    }
    if let Some(kptr) = fast_klass_ptr
        && flags & (0x0100 | 0x0400 | 0x0020) == 0
        && code.exception_table.is_empty()
        && !target.class.name.starts_with(b"sun/security/provider/")
        && !matches!(
            target.class.name,
            b"java/util/BitSet"
                | b"java/lang/CharacterDataLatin1"
                | b"java/util/jar/JarFile"
                | b"java/util/zip/ZipCoder$UTF8ZipCoder"
        )
    {
        let code_key = code.bytes.as_ptr() as usize;
        let compiled_addr = crate::share::oops::methodCounters::compiled_addr(code_key);
        if compiled_addr != 0
            && crate::share::code::codeCache::CodeCache::global().isLiveEntry(compiled_addr)
        {
            let epoch = crate::share::oops::methodCounters::compiled_epoch();
            let fq = frame_qwords_for(compiled_addr);
            let slot = (((site_ptr >> 4) as usize) ^ (kptr >> 4)) & 255;
            CALL_FAST_CACHE.with(|c| {
                c.borrow_mut()[slot] = CallFastEntry {
                    site: site_ptr,
                    klass_ptr: kptr,
                    epoch,
                    compiled_addr,
                    frame_qwords: fq,
                };
            });
        }
    }
    match bytecodeInterpreter::execute_labeled(
        &loader,
        &target,
        code,
        values,
        &mut io::sink(),
        depth,
        flags,
        Some((name, descriptor)),
    ) {
        Ok(value) => match value {
            Some(v) => call_result_raw(&loader, &v),
            None => 0,
        },
        Err(error) => {
            if std::env::var_os("JVM25_JIT_DEBUG").is_some() {
                eprintln!("[callmethod] execute failed: {error}");
            }
            if let Some(handle) = bytecodeInterpreter::throwable_of(&error) {
                runtime::set_pending_throw(handle);
                0
            } else {
                deopt()
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Stub escape / unwind.
// ---------------------------------------------------------------------------

/// Unwind entry called by every trampoline when a pending outcome was
/// recorded.  `frame` is the rbp of the JIT frame that called the
/// stub.  The sequence performs exactly that frame's epilogue plus
/// `ret`: `rsp = frame + 16`, `rbp = [frame]`, `jmp [frame + 8]`.
///
/// Nested activations need no chain walk: every JIT activation is
/// entered through `runtime::invoke_raw` (`call rax`), so the caller
/// frame's return address is always *this* activation's post-call
/// landing pad inside `invoke_raw`.  `try_invoke` consumes the pending
/// outcome and reports it to whoever invoked the compiled code — for
/// stub-routed calls that is `h_call_method`, which re-arms the
/// pending channel so the next trampoline up the stack unwinds the
/// next JIT frame.  The outcome therefore cascades activation by
/// activation until it reaches the outermost `try_invoke`, covering
/// JIT→JIT, JIT→stub→interpreter→JIT and interpreter-nested chains.
/// Never returns.
/// When the nmethod metadata carries an epilogue offset, the unwind
/// jumps to `entry + epilogue_off` with `rbp` still pointing at the
/// JIT frame: the epilogue's `lea rsp,[rbp-8k]; pops; pop rbp; ret`
/// restores every callee-saved register the prologue pushed before
/// returning to the `invoke_raw` landing pad.  The legacy
/// `rsp = frame + 16` path skips those pops and would leave
/// callee-saved registers corrupted for the Rust caller.
pub unsafe extern "C" fn jit_unwind(frame: u64) -> ! {
    let entry = runtime::current_nmethod();
    let off = epilogue_off_for(entry);
    if off != 0 {
        let target = entry + off as usize;
        unsafe {
            core::arch::asm!(
                "mov rbp, {frame}",
                "jmp {target}",
                frame = in(reg) frame,
                target = in(reg) target,
                options(noreturn),
            );
        }
    }
    let saved_rbp = unsafe { *(frame as *const u64) };
    let rsp = frame + 16;
    let ret = unsafe { *((frame + 8) as *const u64) };
    unsafe {
        core::arch::asm!(
            "mov rsp, {rsp}",
            "mov rbp, {saved}",
            "jmp {target}",
            rsp = in(reg) rsp,
            saved = in(reg) saved_rbp,
            target = in(reg) ret,
            options(noreturn),
        );
    }
}

// ---------------------------------------------------------------------------
// Stub table: RuntimeStub -> trampoline address.
// ---------------------------------------------------------------------------

struct StubEntry {
    stub: RuntimeStub,
    handler: StubHandler,
}

fn stub_entries() -> &'static [StubEntry] {
    static ENTRIES: OnceLock<Vec<StubEntry>> = OnceLock::new();
    ENTRIES.get_or_init(|| {
        vec![
            StubEntry { stub: RuntimeStub::SafepointPoll, handler: h_safepoint_poll },
            StubEntry { stub: RuntimeStub::Deoptimize, handler: h_deoptimize },
            StubEntry { stub: RuntimeStub::ArithmeticException, handler: h_arithmetic_exception },
            StubEntry { stub: RuntimeStub::NullPointerException, handler: h_null_pointer_exception },
            StubEntry { stub: RuntimeStub::ArrayIndexOutOfBounds, handler: h_array_index_out_of_bounds },
            StubEntry { stub: RuntimeStub::ArrayStoreException, handler: h_array_store_exception },
            StubEntry { stub: RuntimeStub::NewInstance, handler: h_new_instance },
            StubEntry { stub: RuntimeStub::NewArray, handler: h_new_array },
            StubEntry { stub: RuntimeStub::AnewArray, handler: h_anew_array },
            StubEntry { stub: RuntimeStub::MultianewArray, handler: h_multianew_array },
            StubEntry { stub: RuntimeStub::CheckCast, handler: h_check_cast },
            StubEntry { stub: RuntimeStub::InstanceOf, handler: h_instance_of },
            StubEntry { stub: RuntimeStub::MonitorEnter, handler: h_monitor_enter },
            StubEntry { stub: RuntimeStub::MonitorExit, handler: h_monitor_exit },
            StubEntry { stub: RuntimeStub::Throw, handler: h_throw },
            StubEntry { stub: RuntimeStub::GetField, handler: h_get_field },
            StubEntry { stub: RuntimeStub::PutField, handler: h_put_field },
            StubEntry { stub: RuntimeStub::GetStatic, handler: h_get_static },
            StubEntry { stub: RuntimeStub::PutStatic, handler: h_put_static },
            StubEntry { stub: RuntimeStub::ArrayLength, handler: h_array_length },
            StubEntry { stub: RuntimeStub::ArrayLoad, handler: h_array_load },
            StubEntry { stub: RuntimeStub::ArrayStore, handler: h_array_store },
            StubEntry { stub: RuntimeStub::FloatRem, handler: h_float_rem },
            StubEntry { stub: RuntimeStub::FloatConvert, handler: h_float_convert },
            StubEntry { stub: RuntimeStub::UnresolvedField, handler: h_unresolved_field },
            StubEntry { stub: RuntimeStub::UnresolvedCall, handler: h_unresolved_call },
            StubEntry { stub: RuntimeStub::ExcCheck, handler: h_exc_check },
            StubEntry { stub: RuntimeStub::RethrowExc, handler: h_rethrow_exc },
            StubEntry { stub: RuntimeStub::InvokeDynamic, handler: h_invoke_dynamic },
            StubEntry { stub: RuntimeStub::Ldc, handler: h_ldc },
        ]
    })
}

/// Emits the per-stub trampoline machine code:
///
/// ```text
///   sub rsp, 0x28            ; shadow space + one stack arg slot
///   mov [rsp+0x20], rbp      ; 5th argument: JIT frame base
///   mov rax, <handler>
///   call rax                 ; -> extern "C" handler
///                            ;    (rcx..r9 = operands, stack arg = rbp)
///   mov [rsp+0x20], rax      ; save stub result
///   mov rax, <flow_check>
///   call rax                 ; -> pending outcome? 1 : 0
///   test eax, eax
///   jz  ret_path             ; RET_CONTINUE: value in rax/xmm0
///   ; ---- unwind to invoke_raw post-call landing pad ----
///   mov rcx, rbp             ; innermost JIT frame base
///   mov rax, <jit_unwind>
///   jmp rax                  ; never returns
/// ret_path:
///   mov rax, [rsp+0x20]
///   movq xmm0, rax
///   add rsp, 0x28
///   ret
/// ```
///
/// On the unwind path `jit_unwind` walks the rbp chain to the
/// outermost JIT frame of the current `try_invoke` activation and
/// jumps to the post-`call {f}` landing pad inside `invoke_raw`, so
/// `rsp` becomes exactly the value the JIT epilogue would have
/// produced and `rip` lands where the pending outcome is read back
/// into TLS by Rust.
/// Debug aid (JVM25_FIELD_DEBUG): last stub caller's return address
/// inside JIT code, written by every trampoline.  Racy by design —
/// diagnostic only.
#[unsafe(no_mangle)]
pub static mut STUB_CALLER_PC: u64 = 0;

/// Emits `mov r10,[rsp+0x28]; mov r11,&STUB_CALLER_PC; mov [r11],r10`
/// right after the `sub rsp,0x28` prologue: captures the JIT return
/// address (top of stack at trampoline entry) for diagnostics.
fn emit_caller_pc_capture(b: &mut Vec<u8>) {
    let addr = unsafe { &raw const STUB_CALLER_PC } as usize;
    b.extend_from_slice(&[0x4C, 0x8B, 0x54, 0x24, 0x28]); // mov r10,[rsp+0x28]
    b.extend_from_slice(&[0x49, 0xBB]); // mov r11, imm64
    b.extend_from_slice(&(addr as u64).to_le_bytes());
    b.extend_from_slice(&[0x4D, 0x89, 0x13]); // mov [r11],r10
}

fn field_debug_enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| std::env::var_os("JVM25_FIELD_DEBUG").is_some())
}

fn trampoline_bytes(handler_addr: usize) -> Vec<u8> {
    let check_addr = stub_flow_check as *const () as usize;
    let unwind_addr = jit_unwind as *const () as usize;
    let mut b = Vec::with_capacity(140);
    b.extend_from_slice(&[0x48, 0x83, 0xEC, 0x28]); // sub rsp,0x28
    if field_debug_enabled() {
        emit_caller_pc_capture(&mut b);
    }
    // Win64 stack argument 5 ([rsp+0x20] after the sub, i.e. the qword
    // above the 32-byte shadow space): the JIT frame base in rbp.
    b.extend_from_slice(&[0x48, 0x89, 0x6C, 0x24, 0x20]); // mov [rsp+0x20],rbp
    b.extend_from_slice(&[0x48, 0xB8]); // mov rax, imm64
    b.extend_from_slice(&(handler_addr as u64).to_le_bytes());
    b.extend_from_slice(&[0xFF, 0xD0]); // call rax
    b.extend_from_slice(&[0x48, 0x89, 0x44, 0x24, 0x20]);
    b.extend_from_slice(&[0x48, 0xB8]); // mov rax, imm64
    b.extend_from_slice(&(check_addr as u64).to_le_bytes());
    b.extend_from_slice(&[0xFF, 0xD0]); // call rax
    b.extend_from_slice(&[0x85, 0xC0]); // test eax,eax
    let jz_pos = b.len();
    b.extend_from_slice(&[0x0F, 0x84, 0, 0, 0, 0]); // jz rel32 -> ret_path
    // unwind: jit_unwind(frame=rbp) performs the calling JIT frame's
    // epilogue and jumps to its return address; never returns.
    b.extend_from_slice(&[0x48, 0x8B, 0xCD]); // mov rcx,rbp
    b.extend_from_slice(&[0x48, 0xB8]); // mov rax, imm64
    b.extend_from_slice(&(unwind_addr as u64).to_le_bytes());
    b.extend_from_slice(&[0xFF, 0xE0]); // jmp rax
    // ret_path:
    let ret_pos = b.len();
    let rel = (ret_pos as i32) - ((jz_pos + 6) as i32);
    b[jz_pos + 2..jz_pos + 6].copy_from_slice(&rel.to_le_bytes());
    b.extend_from_slice(&[0x48, 0x8B, 0x44, 0x24, 0x20]);
    b.extend_from_slice(&[0x66, 0x48, 0x0F, 0x6E, 0xC0]);
    b.extend_from_slice(&[0x48, 0x83, 0xC4, 0x28]); // add rsp,0x28
    b.push(0xC3); // ret
    b
}

/// Variant of `trampoline_bytes` that never unwinds: the handler's
/// result is returned to the JIT call site even when a pending
/// outcome was recorded.  C2 emits these for calls that are followed
/// by an inline `ExcCheck` + handler dispatch; every other call keeps
/// the unwinding trampoline so pending outcomes propagate unchanged.
fn trampoline_bytes_no_unwind(handler_addr: usize) -> Vec<u8> {
    let mut b = Vec::with_capacity(84);
    b.extend_from_slice(&[0x48, 0x83, 0xEC, 0x28]); // sub rsp,0x28
    if field_debug_enabled() {
        emit_caller_pc_capture(&mut b);
    }
    b.extend_from_slice(&[0x48, 0x89, 0x6C, 0x24, 0x20]); // mov [rsp+0x20],rbp
    b.extend_from_slice(&[0x48, 0xB8]); // mov rax, imm64
    b.extend_from_slice(&(handler_addr as u64).to_le_bytes());
    b.extend_from_slice(&[0xFF, 0xD0]); // call rax
    b.extend_from_slice(&[0x48, 0x89, 0x44, 0x24, 0x20]);
    b.extend_from_slice(&[0x48, 0x8B, 0x44, 0x24, 0x20]); // mov rax,[rsp+0x20]
    b.extend_from_slice(&[0x66, 0x48, 0x0F, 0x6E, 0xC0]); // movq xmm0,rax
    b.extend_from_slice(&[0x48, 0x83, 0xC4, 0x28]); // add rsp,0x28
    b.push(0xC3); // ret
    b
}

static STUB_MAP: OnceLock<BTreeMap<RuntimeStub, u64>> = OnceLock::new();
static STUB_MAP_NO_UNWIND: OnceLock<BTreeMap<RuntimeStub, u64>> = OnceLock::new();

fn emit_stub_map(unwind: bool) -> BTreeMap<RuntimeStub, u64> {
    let entries = stub_entries();
    let mut code = Vec::with_capacity(entries.len() * 80);
    let mut offsets = Vec::with_capacity(entries.len());
    for entry in entries {
        offsets.push(code.len());
        let bytes = if unwind {
            trampoline_bytes(entry.handler as usize)
        } else {
            trampoline_bytes_no_unwind(entry.handler as usize)
        };
        code.extend_from_slice(&bytes);
    }
    let base = publish_executable(&code, code.len().max(4096)).unwrap_or(0);
    let mut map = BTreeMap::new();
    if base != 0 {
        for (entry, off) in entries.iter().zip(offsets) {
            map.insert(entry.stub, (base + off) as u64);
        }
    }
    if std::env::var_os("JVM25_DUMP_STUBS").is_some() {
        eprintln!("[stub-map] unwind={unwind} base={base:#x} len={:#x}", code.len());
        for (k, v) in map.iter() {
            eprintln!("  {k:?} -> {v:#x} (off {:#x})", v - base as u64);
        }
    }
    map
}

/// Builds the stub table once: emits every trampoline into a single
/// RWX page and maps each `RuntimeStub` to its trampoline address.
/// These are the addresses `BackendOptions.stubs` receives.
pub fn stub_map() -> BTreeMap<RuntimeStub, u64> {
    STUB_MAP.get_or_init(|| emit_stub_map(true)).clone()
}

/// Same stub table as `stub_map` but with non-unwinding trampolines:
/// handlers always return to the JIT call site so the caller can run
/// its own pending-outcome dispatch (`ExcCheck`) for exception
/// handlers.  Used by the C2 backend for calls inside `try` regions.
pub fn stub_map_no_unwind() -> BTreeMap<RuntimeStub, u64> {
    STUB_MAP_NO_UNWIND
        .get_or_init(|| emit_stub_map(false))
        .clone()
}

#[cfg(test)]
mod tests {
    use super::prologue_frame_qwords;

    #[test]
    fn prologue_frame_qwords_c1_style() {
        // push rbp; mov rbp,rsp; sub rsp,0x80  ->  16 qwords
        let code = [0x55, 0x48, 0x89, 0xe5, 0x48, 0x81, 0xec, 0x80, 0, 0, 0];
        assert_eq!(prologue_frame_qwords(&code), 16);
    }

    #[test]
    fn prologue_frame_qwords_c2_saved_regs() {
        // push rbp; mov rbp,rsp; push rbx; push r12; sub rsp,0x40
        // -> 2 saved + 8 frame qwords = 10
        let code = [
            0x55, 0x48, 0x89, 0xe5, 0x53, 0x41, 0x54, 0x48, 0x81, 0xec, 0x40, 0, 0, 0,
        ];
        assert_eq!(prologue_frame_qwords(&code), 10);
    }

    #[test]
    fn prologue_frame_qwords_imm8_and_no_frame() {
        // push rbp; mov rbp,rsp; push rbp? no — push rax; sub rsp,0x18
        // -> 1 saved + 3 frame qwords = 4
        let code = [0x55, 0x48, 0x89, 0xe5, 0x50, 0x48, 0x83, 0xec, 0x18];
        assert_eq!(prologue_frame_qwords(&code), 4);
        // prologue only, no frame body -> just the pushes
        let code = [0x55, 0x48, 0x89, 0xe5, 0x53, 0x5d, 0xc3];
        assert_eq!(prologue_frame_qwords(&code), 1);
        // not a prologue at all
        assert_eq!(prologue_frame_qwords(&[0x90, 0x90]), 0);
    }
}
