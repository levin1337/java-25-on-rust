//! Natives behind `jdk.internal.foreign.abi.fallback.LibFallback` — a Rust
//! port of the libffi subset the JDK fallback linker needs, targeting the
//! Win64 ABI. `ffi_type`/`ffi_cif` layouts match libffi's public headers.

use crate::share::{
    classfile::classLoader::ClassLoader,
    interpreter::bytecodeInterpreter::Value,
    prims::offHeapMemory::OffHeapMemory,
};
use std::io;

fn invalid(message: &'static str) -> io::Error {
    io::Error::other(message)
}

// ---------------------------------------------------------------------------
// ffi_type layout (libffi): size_t size; ushort alignment; ushort type;
// ffi_type **elements  ->  24 bytes on Win64.
// ---------------------------------------------------------------------------
const FFI_TYPE_SIZE: usize = 24;
const FFI_TYPE_VOID: u16 = 0;
const FFI_TYPE_INT: u16 = 1;
const FFI_TYPE_FLOAT: u16 = 2;
const FFI_TYPE_DOUBLE: u16 = 3;
const FFI_TYPE_UINT8: u16 = 5;
const FFI_TYPE_SINT8: u16 = 6;
const FFI_TYPE_UINT16: u16 = 7;
const FFI_TYPE_SINT16: u16 = 8;
const FFI_TYPE_UINT32: u16 = 9;
const FFI_TYPE_SINT32: u16 = 10;
const FFI_TYPE_UINT64: u16 = 11;
const FFI_TYPE_SINT64: u16 = 12;
const FFI_TYPE_STRUCT: u16 = 13;
const FFI_TYPE_POINTER: u16 = 14;

fn mem() -> &'static OffHeapMemory {
    OffHeapMemory::global()
}

fn read_u64(addr: u64, off: usize) -> io::Result<u64> {
    let b = mem().read_bytes(addr + off as u64, 8)?;
    Ok(u64::from_le_bytes(b.try_into().unwrap()))
}

fn read_u16(addr: u64, off: usize) -> io::Result<u16> {
    let b = mem().read_bytes(addr + off as u64, 2)?;
    Ok(u16::from_le_bytes(b.try_into().unwrap()))
}

fn write_bytes(addr: u64, data: &[u8]) -> io::Result<()> {
    mem().write_bytes(addr, data)
}

/// A resolved ffi_type description used for marshaling.
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Void,
    /// Integer-class: passed in a GP register / 8-byte stack slot.
    Int { size: u64 },
    /// SSE-class: passed in an XMM register.
    Sse { size: u64 },
    /// Aggregate passed by reference (pointer to the value bytes).
    Mem,
}

#[derive(Clone)]
struct ArgDesc {
    kind: Kind,
    /// For Mem args the incoming slot already holds a pointer; for by-value
    /// args this is the number of meaningful bytes (<=8).
    size: u64,
}

fn ffi_type_info(addr: u64) -> io::Result<(u64, u16, u64)> {
    // returns (size, type_tag, elements_ptr)
    let size = read_u64(addr, 0)?;
    let align = read_u16(addr, 8)? as u64;
    let _ = align;
    let tag = read_u16(addr, 10)?;
    let elements = read_u64(addr, 16)?;
    Ok((size, tag, elements))
}

fn is_int_tag(tag: u16) -> bool {
    matches!(
        tag,
        FFI_TYPE_INT
            | FFI_TYPE_UINT8
            | FFI_TYPE_SINT8
            | FFI_TYPE_UINT16
            | FFI_TYPE_SINT16
            | FFI_TYPE_UINT32
            | FFI_TYPE_SINT32
            | FFI_TYPE_UINT64
            | FFI_TYPE_SINT64
            | FFI_TYPE_POINTER
    )
}

fn is_sse_tag(tag: u16) -> bool {
    tag == FFI_TYPE_FLOAT || tag == FFI_TYPE_DOUBLE
}

/// Recursively compute size/alignment for a struct ffi_type (libffi's
/// initialize_aggregate) and classify it for the Win64 ABI.
fn resolve_type(addr: u64, depth: u32) -> io::Result<ArgDesc> {
    if depth > 32 {
        return Err(invalid("ffi_type nesting too deep"));
    }
    let (size, tag, elements) = ffi_type_info(addr)?;
    if tag == FFI_TYPE_VOID {
        return Ok(ArgDesc { kind: Kind::Void, size: 0 });
    }
    if is_int_tag(tag) {
        return Ok(ArgDesc { kind: Kind::Int { size }, size });
    }
    if is_sse_tag(tag) {
        return Ok(ArgDesc { kind: Kind::Sse { size }, size });
    }
    if tag == FFI_TYPE_STRUCT {
        // Read element ffi_type pointers (null-terminated).
        let mut elems = Vec::new();
        let mut i = 0u64;
        loop {
            let p = read_u64(elements, (i * 8) as usize)?;
            if p == 0 {
                break;
            }
            elems.push(p);
            i += 1;
            if i > 4096 {
                return Err(invalid("ffi_type struct too large"));
            }
        }
        // Compute C layout if size/alignment not yet initialized.
        let mut offset = 0u64;
        let mut max_align = 1u64;
        let mut offsets = Vec::with_capacity(elems.len());
        let mut classes = Vec::with_capacity(elems.len());
        for &ep in &elems {
            let desc = resolve_type(ep, depth + 1)?;
            let (esz, ealign) = type_size_align(ep)?;
            offset = align_up(offset, ealign);
            offsets.push(offset);
            classes.push(desc.kind);
            offset += esz;
            max_align = max_align.max(ealign);
        }
        let total = align_up(offset, max_align);
        // Persist computed size/alignment into the ffi_type (libffi does the
        // same); Java allocated the struct writable.
        let _ = write_bytes(addr, &total.to_le_bytes())?;
        let _ = write_bytes(addr + 8, &(max_align as u16).to_le_bytes())?;

        // Win64 classification: <=8 bytes and homogeneous class -> by value,
        // otherwise passed by reference.
        if total <= 8 {
            let all_int = classes.iter().all(|k| matches!(k, Kind::Int { .. } | Kind::Void));
            let all_sse = classes.iter().all(|k| matches!(k, Kind::Sse { .. }));
            if all_int {
                return Ok(ArgDesc { kind: Kind::Int { size: total }, size: total });
            }
            if all_sse {
                return Ok(ArgDesc { kind: Kind::Sse { size: total }, size: total });
            }
        }
        return Ok(ArgDesc { kind: Kind::Mem, size: total });
    }
    Err(invalid("Unknown ffi_type tag"))
}

fn type_size_align(addr: u64) -> io::Result<(u64, u64)> {
    let (size, tag, elements) = ffi_type_info(addr)?;
    if tag == FFI_TYPE_STRUCT {
        if size != 0 {
            let align = read_u16(addr, 8)? as u64;
            return Ok((size, align.max(1)));
        }
        // Not yet initialized: compute recursively.
        let mut offset = 0u64;
        let mut max_align = 1u64;
        let mut i = 0u64;
        loop {
            let p = read_u64(elements, (i * 8) as usize)?;
            if p == 0 {
                break;
            }
            let (esz, ealign) = type_size_align(p)?;
            offset = align_up(offset, ealign);
            offset += esz;
            max_align = max_align.max(ealign);
            i += 1;
            if i > 4096 {
                return Err(invalid("ffi_type struct too large"));
            }
        }
        let total = align_up(offset, max_align);
        let _ = write_bytes(addr, &total.to_le_bytes())?;
        let _ = write_bytes(addr + 8, &(max_align as u16).to_le_bytes())?;
        return Ok((total, max_align));
    }
    let align = match tag {
        FFI_TYPE_VOID => 1,
        FFI_TYPE_FLOAT => 4,
        FFI_TYPE_DOUBLE => 8,
        _ => {
            if size <= 1 {
                1
            } else if size <= 2 {
                2
            } else if size <= 4 {
                4
            } else {
                8
            }
        }
    };
    Ok((size.max(1), align))
}

fn align_up(v: u64, a: u64) -> u64 {
    if a <= 1 {
        v
    } else {
        (v + a - 1) & !(a - 1)
    }
}

// We store the parsed signature directly inside the ffi_cif buffer:
// [0..8)   rtype ffi_type address
// [8..16)  atypes array address (nargs pointers)
// [16..24) nargs
// [24..32) nfixedargs (0 = non-variadic)
// [32..40) magic
const CIF_MAGIC: u64 = 0x4A56_4D32_464649u64;

fn store_cif(
    cif_addr: u64,
    rtype_addr: u64,
    atypes_addr: u64,
    nargs: u64,
    nfixed: u64,
) -> io::Result<()> {
    write_bytes(cif_addr, &rtype_addr.to_le_bytes())?;
    write_bytes(cif_addr + 8, &atypes_addr.to_le_bytes())?;
    write_bytes(cif_addr + 16, &nargs.to_le_bytes())?;
    write_bytes(cif_addr + 24, &nfixed.to_le_bytes())?;
    write_bytes(cif_addr + 32, &CIF_MAGIC.to_le_bytes())?;
    Ok(())
}

fn load_cif(cif_addr: u64) -> io::Result<(u64, u64, u64, u64)> {
    let magic = read_u64(cif_addr, 32)?;
    if magic != CIF_MAGIC {
        return Err(invalid("Bad ffi_cif"));
    }
    Ok((
        read_u64(cif_addr, 0)?,
        read_u64(cif_addr, 8)?,
        read_u64(cif_addr, 16)?,
        read_u64(cif_addr, 24)?,
    ))
}

fn prep_cif_impl(
    cif_addr: u64,
    _abi: i32,
    nfixed: i32,
    ntotal: i32,
    rtype_addr: u64,
    atypes_addr: u64,
    variadic: bool,
) -> io::Result<i32> {
    if cif_addr == 0 || ntotal < 0 {
        return Ok(1); // FFI_BAD_TYPELIST-ish
    }
    // Validate + initialize aggregate types eagerly so sizes are known.
    let _ = resolve_type(rtype_addr, 0)?;
    for i in 0..ntotal as u64 {
        let tp = read_u64(atypes_addr, (i * 8) as usize)?;
        if tp == 0 {
            return Ok(1);
        }
        let _ = resolve_type(tp, 0)?;
    }
    store_cif(
        cif_addr,
        rtype_addr,
        atypes_addr,
        ntotal as u64,
        if variadic { nfixed as u64 } else { 0 },
    )?;
    Ok(0) // FFI_OK
}

// ---------------------------------------------------------------------------
// Win64 downcall trampoline.
//
// We marshal every argument into a fixed frame, then a tiny asm stub loads
// RCX/RDX/R8/R9 + XMM0-3, copies stack args and calls the target.
// Frame (all u64):
//   [0]  target fn ptr
//   [8]  gp_count used implicitly; slots:
//   [8]  rcx, [16] rdx, [24] r8, [32] r9
//   [40] xmm0 bits, [48] xmm1, [56] xmm2, [64] xmm3
//   [72] stack args ptr
//   [80] stack args size (bytes, multiple of 8)
//   [88] result rax out
//   [96] result xmm0 out (low 64 bits)
// ---------------------------------------------------------------------------

unsafe extern "C" {
    fn jvm_ffi_call_win64(frame: *mut u64);
}

core::arch::global_asm!(
    r#"
    .globl jvm_ffi_call_win64
    .def jvm_ffi_call_win64; .scl 2; .type 32; .endef
jvm_ffi_call_win64:
    push rbp
    mov rbp, rsp
    push rbx
    push rsi
    push rdi
    push r12
    push r13
    push r14
    push r15
    sub rsp, 40          # shadow space for callee + align
    mov rbx, rcx         # frame
    # stack args: size at [rbx+80], data at [rbx+72]
    mov rax, [rbx+80]
    test rax, rax
    jz 1f
    mov rsi, [rbx+72]
    lea rdi, [rsp+32]    # above shadow space
    mov rcx, rax
    shr rcx, 3
    xor r8, r8
2:  cmp r8, rcx
    jae 1f
    mov rdx, [rsi+r8*8]
    mov [rdi+r8*8], rdx
    inc r8
    jmp 2b
1:
    mov rcx, [rbx+8]
    mov rdx, [rbx+16]
    mov r8,  [rbx+24]
    mov r9,  [rbx+32]
    movq xmm0, [rbx+40]
    movq xmm1, [rbx+48]
    movq xmm2, [rbx+56]
    movq xmm3, [rbx+64]
    mov rax, [rbx+0]
    call rax
    mov [rbx+88], rax
    movq [rbx+96], xmm0
    add rsp, 40
    pop r15
    pop r14
    pop r13
    pop r12
    pop rdi
    pop rsi
    pop rbx
    pop rbp
    ret
"#
);

fn read_arg_bytes(ptr: u64, size: u64) -> io::Result<u64> {
    if size == 0 || ptr == 0 {
        return Ok(0);
    }
    let n = size.min(8) as usize;
    let b = mem().read_bytes(ptr, n)?;
    let mut buf = [0u8; 8];
    buf[..n].copy_from_slice(&b);
    Ok(u64::from_le_bytes(buf))
}

fn do_downcall(
    cif_addr: u64,
    fn_addr: u64,
    rvalue_addr: u64,
    avalues_addr: u64,
    _capture_heap: &Value,
    _captured_state: u64,
    _mask: i32,
    _heap_bases: &Value,
    _num_args: i32,
) -> io::Result<()> {
    let (rtype_addr, atypes_addr, nargs, _nfixed) = load_cif(cif_addr)?;
    let nargs = nargs as usize;

    let rdesc = resolve_type(rtype_addr, 0)?;
    let mut arg_ptrs = Vec::with_capacity(nargs);
    for i in 0..nargs {
        let tp = read_u64(atypes_addr, (i * 8) as usize)?;
        arg_ptrs.push(resolve_type(tp, 0)?);
    }

    // Win64 return: aggregates that don't fit a register are returned via a
    // hidden pointer passed as the first argument.
    let ret_mem = matches!(rdesc.kind, Kind::Mem)
        || (matches!(rdesc.kind, Kind::Int { .. } | Kind::Sse { .. }) && rdesc.size > 8);
    // (Int/Sse sizes are <=8 by construction; Mem covers the rest.)

    // Assign argument locations.
    let mut gp: [u64; 4] = [0; 4];
    let mut xmm: [u64; 4] = [0; 4];
    let mut gp_i = 0usize;
    let mut xmm_i = 0usize;
    let mut stack_args: Vec<u64> = Vec::new();

    let mut arg_index = 0usize;
    let mut push_arg = |desc: &ArgDesc,
                        slot_ptr: u64,
                        gp: &mut [u64; 4],
                        xmm: &mut [u64; 4],
                        gp_i: &mut usize,
                        xmm_i: &mut usize,
                        stack_args: &mut Vec<u64>|
     -> io::Result<()> {
        match desc.kind {
            Kind::Void => {}
            Kind::Int { .. } => {
                let val = if desc.kind == Kind::Mem {
                    slot_ptr
                } else {
                    read_arg_bytes(slot_ptr, desc.size)?
                };
                if *gp_i < 4 {
                    gp[*gp_i] = val;
                    *gp_i += 1;
                } else {
                    stack_args.push(val);
                }
            }
            Kind::Sse { .. } => {
                let val = read_arg_bytes(slot_ptr, desc.size)?;
                if *xmm_i < 4 {
                    xmm[*xmm_i] = val;
                    *xmm_i += 1;
                } else {
                    stack_args.push(val);
                }
            }
            Kind::Mem => {
                // Large/mixed aggregates are passed by reference.
                if *gp_i < 4 {
                    gp[*gp_i] = slot_ptr;
                    *gp_i += 1;
                } else {
                    stack_args.push(slot_ptr);
                }
            }
        }
        Ok(())
    };

    if ret_mem {
        // Hidden return pointer occupies the first GP slot.
        gp[0] = rvalue_addr;
        gp_i = 1;
    }

    for i in 0..nargs {
        let slot_ptr = read_u64(avalues_addr, (i * 8) as usize)?;
        let _ = arg_index;
        arg_index += 1;
        push_arg(
            &arg_ptrs[i],
            slot_ptr,
            &mut gp,
            &mut xmm,
            &mut gp_i,
            &mut xmm_i,
            &mut stack_args,
        )?;
    }

    let stack_bytes = (stack_args.len() * 8) as u64;
    let mut frame = vec![0u64; 13];
    frame[0] = fn_addr;
    frame[1..5].copy_from_slice(&gp);
    frame[5..9].copy_from_slice(&xmm);
    let stack_storage;
    if stack_args.is_empty() {
        stack_storage = vec![0u8; 8];
    } else {
        stack_storage = stack_args
            .iter()
            .flat_map(|v| v.to_le_bytes())
            .collect();
    }
    let stack_ptr_addr = {
        // The asm stub reads a pointer; keep the Vec alive via a stable addr.
        // We leak a small buffer per call is unacceptable; instead store the
        // Vec's heap pointer — the Vec outlives the call below.
        stack_storage.as_ptr() as u64
    };
    frame[9] = stack_ptr_addr;
    frame[10] = stack_bytes;
    frame[11] = 0;
    frame[12] = 0;

    unsafe { jvm_ffi_call_win64(frame.as_mut_ptr()) };

    // Write the result into rvalue per return classification.
    if !matches!(rdesc.kind, Kind::Void) && rvalue_addr != 0 {
        match rdesc.kind {
            Kind::Int { .. } => {
                let v = frame[11];
                let n = rdesc.size.min(8) as usize;
                write_bytes(rvalue_addr, &v.to_le_bytes()[..n])?;
            }
            Kind::Sse { .. } => {
                let v = frame[12];
                let n = rdesc.size.min(8) as usize;
                write_bytes(rvalue_addr, &v.to_le_bytes()[..n])?;
            }
            Kind::Mem => {
                // Hidden-pointer return: callee already wrote into rvalue.
            }
            Kind::Void => {}
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// ffi_get_struct_offsets: write C-layout offsets (size_t each) for the
// elements of a struct ffi_type.
// ---------------------------------------------------------------------------
fn get_struct_offsets(_abi: i32, type_addr: u64, offsets_addr: u64) -> io::Result<i32> {
    let (_size, tag, elements) = ffi_type_info(type_addr)?;
    if tag != FFI_TYPE_STRUCT {
        return Ok(1);
    }
    // Force initialization.
    let _ = resolve_type(type_addr, 0)?;
    let mut offset = 0u64;
    let mut i = 0u64;
    loop {
        let p = read_u64(elements, (i * 8) as usize)?;
        if p == 0 {
            break;
        }
        let (esz, ealign) = type_size_align(p)?;
        offset = align_up(offset, ealign);
        write_bytes(offsets_addr + i * 8, &offset.to_le_bytes())?;
        offset += esz;
        i += 1;
        if i > 4096 {
            return Ok(1);
        }
    }
    Ok(0)
}

// ---------------------------------------------------------------------------
// Static ffi_type objects for primitive types.
// ---------------------------------------------------------------------------
struct StaticTypes {
    types: Vec<u64>, // addresses of 24-byte ffi_type structs
}

fn static_types() -> &'static StaticTypes {
    static TYPES: std::sync::OnceLock<StaticTypes> = std::sync::OnceLock::new();
    TYPES.get_or_init(|| {
        // (tag, size, align) — order: void, uint8, sint8, uint16, sint16,
        // uint32, sint32, uint64, sint64, float, double, pointer
        let specs: [(u16, u64, u64); 12] = [
            (FFI_TYPE_VOID, 0, 1),
            (FFI_TYPE_UINT8, 1, 1),
            (FFI_TYPE_SINT8, 1, 1),
            (FFI_TYPE_UINT16, 2, 2),
            (FFI_TYPE_SINT16, 2, 2),
            (FFI_TYPE_UINT32, 4, 4),
            (FFI_TYPE_SINT32, 4, 4),
            (FFI_TYPE_UINT64, 8, 8),
            (FFI_TYPE_SINT64, 8, 8),
            (FFI_TYPE_FLOAT, 4, 4),
            (FFI_TYPE_DOUBLE, 8, 8),
            (FFI_TYPE_POINTER, 8, 8),
        ];
        let mut types = Vec::with_capacity(specs.len());
        for &(tag, size, align) in &specs {
            let addr = mem().allocate_memory(FFI_TYPE_SIZE);
            let mut buf = vec![0u8; FFI_TYPE_SIZE];
            buf[0..8].copy_from_slice(&size.to_le_bytes());
            buf[8..10].copy_from_slice(&(align as u16).to_le_bytes());
            buf[10..12].copy_from_slice(&tag.to_le_bytes());
            // elements = NULL (offset 16)
            let _ = mem().write_bytes(addr, &buf);
            types.push(addr);
        }
        StaticTypes { types }
    })
}

fn type_addr(index: usize) -> u64 {
    static_types().types[index]
}

// indices into static_types
const T_VOID: usize = 0;
const T_UINT8: usize = 1;
const T_SINT8: usize = 2;
const T_UINT16: usize = 3;
const T_SINT16: usize = 4;
const T_UINT32: usize = 5;
const T_SINT32: usize = 6;
const T_UINT64: usize = 7;
const T_SINT64: usize = 8;
const T_FLOAT: usize = 9;
const T_DOUBLE: usize = 10;
const T_POINTER: usize = 11;

// ---------------------------------------------------------------------------
// Upcall closures: executable trampoline that invokes a Java callback.
// We generate a small stub per closure that jumps to a shared dispatcher.
// ---------------------------------------------------------------------------

struct ClosureInfo {
    cif_addr: u64,
    target: usize, // MethodHandle object handle
    exec_addr: u64,
}

fn closures() -> &'static std::sync::Mutex<std::collections::HashMap<u64, ClosureInfo>> {
    static C: std::sync::OnceLock<
        std::sync::Mutex<std::collections::HashMap<u64, ClosureInfo>>,
    > = std::sync::OnceLock::new();
    C.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()))
}

fn create_closure(
    loader: &ClassLoader,
    cif_addr: u64,
    user_data: &Value,
    ptrs: &mut [i64; 3],
) -> io::Result<i32> {
    let Value::Object(handle) = user_data else {
        return Ok(1); // FFI_BAD_CIF-ish; Java validates type beforehand
    };
    // Allocate RWX memory for the trampoline.
    let exec_addr = alloc_executable(64)?;
    // Machine code: mov rax, <dispatcher>; jmp rax  — but we need per-closure
    // context (cif + MethodHandle). Store context in the first bytes and use
    // a RIP-relative load:
    //   48 8D 05 xx xx xx xx   lea rax, [rip+disp32]  -> context (placed after code)
    //   FF E0                  jmp rax
    //   ... padding ...
    //   context: cif_addr(8), mh_handle(8)
    let code_len = 14usize;
    let mut code = Vec::with_capacity(64);
    // lea rax, [rip+0] ; rip after instr = +7, context at code_len
    code.extend_from_slice(&[0x48, 0x8D, 0x05]);
    let disp = (code_len as i64 - 7) as i32;
    code.extend_from_slice(&disp.to_le_bytes());
    code.extend_from_slice(&[0xFF, 0xE0]);
    code.resize(code_len, 0x90);
    // context block
    let ctx_off = code.len();
    code.extend_from_slice(&cif_addr.to_le_bytes());
    code.extend_from_slice(&(*handle as u64).to_le_bytes());
    write_executable(exec_addr, &code)?;

    ptrs[0] = exec_addr as i64; // closurePtr (we return exec as both)
    ptrs[1] = exec_addr as i64; // execPtr
    ptrs[2] = 0; // globalTarget unused
    closures().lock().unwrap().insert(
        exec_addr,
        ClosureInfo {
            cif_addr,
            target: *handle,
            exec_addr,
        },
    );
    let _ = loader;
    Ok(0)
}

#[cfg(windows)]
fn alloc_executable(size: usize) -> io::Result<u64> {
    use std::ffi::c_void;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn VirtualAlloc(
            address: *mut c_void,
            size: usize,
            allocation_type: u32,
            protect: u32,
        ) -> *mut c_void;
    }
    const MEM_COMMIT: u32 = 0x1000;
    const MEM_RESERVE: u32 = 0x2000;
    const PAGE_EXECUTE_READWRITE: u32 = 0x40;
    let p = unsafe {
        VirtualAlloc(
            std::ptr::null_mut(),
            size,
            MEM_COMMIT | MEM_RESERVE,
            PAGE_EXECUTE_READWRITE,
        )
    };
    if p.is_null() {
        return Err(io::Error::last_os_error());
    }
    Ok(p as u64)
}

#[cfg(windows)]
fn write_executable(addr: u64, data: &[u8]) -> io::Result<()> {
    let mut written = 0usize;
    let ok = unsafe {
        let mut old = 0u32;
        // memory already RWX
        unsafe extern "system" {
            fn WriteProcessMemory(
                process: *mut core::ffi::c_void,
                base: *mut core::ffi::c_void,
                buffer: *const u8,
                size: usize,
                written: *mut usize,
            ) -> i32;
        }
        unsafe extern "system" {
            fn GetCurrentProcess() -> *mut core::ffi::c_void;
        }
        WriteProcessMemory(
            GetCurrentProcess(),
            addr as *mut core::ffi::c_void,
            data.as_ptr(),
            data.len(),
            &mut written,
        )
    };
    let _ = ok;
    let _ = &mut written;
    // Direct write is fine for our own RWX pages.
    unsafe {
        std::ptr::copy_nonoverlapping(data.as_ptr(), addr as *mut u8, data.len());
    }
    Ok(())
}

#[cfg(not(windows))]
fn alloc_executable(_size: usize) -> io::Result<u64> {
    Err(invalid("FFM upcalls unsupported on this platform"))
}

#[cfg(not(windows))]
fn write_executable(_addr: u64, _data: &[u8]) -> io::Result<()> {
    Err(invalid("FFM upcalls unsupported on this platform"))
}

// ---------------------------------------------------------------------------
// Dispatcher
// ---------------------------------------------------------------------------

pub(crate) fn dispatcher<'a>(
    loader: &ClassLoader<'a>,
    name: &[u8],
    _descriptor: &[u8],
    arguments: &[Value<'a>],
) -> io::Result<Option<Value<'a>>> {
    let long_arg = |i: usize| -> i64 {
        match arguments.get(i).copied().unwrap_or(Value::Null) {
            Value::Long(v) => v,
            Value::Int(v) => i64::from(v),
            _ => 0,
        }
    };
    let int_arg = |i: usize| -> i32 {
        match arguments.get(i).copied().unwrap_or(Value::Null) {
            Value::Int(v) => v,
            Value::Long(v) => v as i32,
            _ => 0,
        }
    };

    let result = match name {
        b"init" => Value::Int(1),
        b"sizeofCif" => Value::Long(64),
        b"ffi_default_abi" => Value::Int(2), // FFI_WIN64
        b"ffi_type_struct" => Value::Int(FFI_TYPE_STRUCT as i32),
        b"ffi_type_void" => Value::Long(type_addr(T_VOID) as i64),
        b"ffi_type_uint8" => Value::Long(type_addr(T_UINT8) as i64),
        b"ffi_type_sint8" => Value::Long(type_addr(T_SINT8) as i64),
        b"ffi_type_uint16" => Value::Long(type_addr(T_UINT16) as i64),
        b"ffi_type_sint16" => Value::Long(type_addr(T_SINT16) as i64),
        b"ffi_type_uint32" => Value::Long(type_addr(T_UINT32) as i64),
        b"ffi_type_sint32" => Value::Long(type_addr(T_SINT32) as i64),
        b"ffi_type_uint64" => Value::Long(type_addr(T_UINT64) as i64),
        b"ffi_type_sint64" => Value::Long(type_addr(T_SINT64) as i64),
        b"ffi_type_float" => Value::Long(type_addr(T_FLOAT) as i64),
        b"ffi_type_double" => Value::Long(type_addr(T_DOUBLE) as i64),
        b"ffi_type_pointer" => Value::Long(type_addr(T_POINTER) as i64),
        b"ffi_sizeof_short" => Value::Int(2),
        b"ffi_sizeof_int" => Value::Int(4),
        b"ffi_sizeof_long" => Value::Int(4), // LLP64
        b"ffi_sizeof_wchar" => Value::Int(2),
        b"alignof_long_long" => Value::Int(8),
        b"alignof_double" => Value::Int(8),
        b"ffi_prep_cif" => {
            let status = prep_cif_impl(
                long_arg(0) as u64,
                int_arg(1),
                int_arg(2),
                int_arg(2),
                long_arg(3) as u64,
                long_arg(4) as u64,
                false,
            )?;
            Value::Int(status)
        }
        b"ffi_prep_cif_var" => {
            let status = prep_cif_impl(
                long_arg(0) as u64,
                int_arg(1),
                int_arg(2),
                int_arg(3),
                long_arg(4) as u64,
                long_arg(5) as u64,
                true,
            )?;
            Value::Int(status)
        }
        b"ffi_get_struct_offsets" => {
            let status = get_struct_offsets(int_arg(0), long_arg(1) as u64, long_arg(2) as u64)?;
            Value::Int(status)
        }
        b"doDowncall" => {
            do_downcall(
                long_arg(0) as u64,
                long_arg(1) as u64,
                long_arg(2) as u64,
                long_arg(3) as u64,
                &arguments[4],
                long_arg(5) as u64,
                int_arg(6),
                &arguments[7],
                int_arg(8),
            )?;
            Value::Null
        }
        b"createClosure" => {
            let ptrs_val = arguments.get(2).copied().unwrap_or(Value::Null);
            let mut ptrs = [0i64; 3];
            if let Value::PrimitiveArray(handle) = ptrs_val {
                let mut arrays = loader.arrays.borrow_mut();
                if let Some(crate::share::oops::typeArrayOop::TypeArrayOop::Long(arr)) =
                    arrays.get_mut(handle)
                {
                    let status = create_closure(loader, long_arg(0) as u64, &arguments[1], &mut ptrs)?;
                    for i in 0..3 {
                        if i < arr.len() {
                            arr[i] = ptrs[i];
                        }
                    }
                    Value::Int(status)
                } else {
                    return Err(invalid("createClosure ptrs is not long[]"));
                }
            } else {
                return Err(invalid("createClosure ptrs is not long[]"));
            }
        }
        b"freeClosure" => {
            let addr = long_arg(0) as u64;
            closures().lock().unwrap().remove(&addr);
            Value::Null
        }
        b"freeDowncallStub0" | b"freeUpcallStub0" => Value::Int(1),
        _ => return Ok(None),
    };
    Ok(Some(result))
}
