/*
 * Port of OpenJDK 25 HotSpot C2 compiler entry (share/opto/c2compiler.cpp)
 * reduced to the AbstractCompiler contract used by CompileBroker.
 *
 * `C2Compiler` drives the ported Opto pipeline for `CompLevel::FullOptimization`:
 *   bytecode -> ideal graph (builder) -> GVN/CCP/DCE -> schedule ->
 *   linear-scan register allocation -> x86-64 emission -> CompileOutcome.
 *
 * The executable subset is identical to the C1 tier: primitive int/long
 * signatures and pure local computation.  Heap, calls, monitors, casts,
 * exceptions and division/remainder are rejected by `codegen::validate_supported`
 * rather than emitting incorrect code.
 */

use super::builder::{BuilderContext, ExceptionHandler, MethodCode};
use super::codegen::{BackendError, BackendOptions, ParamKind, ParamSlot};
use super::compile::Compile;
use crate::share::compiler::abstractCompiler::{AbstractCompiler, CompileError, CompilerType};
use crate::share::compiler::compileTask::{CompileOutcome, CompileTask, FailureReason};
use crate::share::compiler::compilerDefinitions::CompLevel;
use crate::share::oops::objLayout::ObjLayoutMode;

pub struct C2Compiler {
    pub compiled_methods: usize,
}

impl C2Compiler {
    pub fn new() -> Self {
        Self {
            compiled_methods: 0,
        }
    }
}

impl Default for C2Compiler {
    fn default() -> Self {
        Self::new()
    }
}

/// Parses the executable-subset descriptor into ABI argument slots.
/// Returns (params in ABI order, total JVM local slots for parameters).
/// `this` occupies local slot 0 for instance methods.
fn parse_params(descriptor: &str, is_static: bool) -> Option<(Vec<ParamSlot>, usize)> {
    let bytes = descriptor.as_bytes();
    let mut params = Vec::new();
    let mut slot = 0usize;
    if !is_static {
        params.push(ParamSlot {
            local_slot: slot,
            kind: ParamKind::Ref,
        });
        slot += 1;
    }
    if bytes.first() != Some(&b'(') {
        return None;
    }
    let mut i = 1usize;
    while i < bytes.len() && bytes[i] != b')' {
        let (kind, width) = match bytes[i] {
            b'B' | b'C' | b'I' | b'S' | b'Z' => (ParamKind::I32, 1usize),
            b'J' => (ParamKind::I64, 2usize),
            b'F' => (ParamKind::F32, 1usize),
            b'D' => (ParamKind::F64, 2usize),
            b'L' => {
                // Reference type: skip to the terminating ';'.
                let mut j = i + 1;
                while j < bytes.len() && bytes[j] != b';' {
                    j += 1;
                }
                if j >= bytes.len() {
                    return None;
                }
                params.push(ParamSlot {
                    local_slot: slot,
                    kind: ParamKind::Ref,
                });
                slot += 1;
                i = j + 1;
                continue;
            }
            b'[' => {
                // Array type: skip the bracket run then the element
                // (primitive letter or L...;).
                let mut j = i;
                while j < bytes.len() && bytes[j] == b'[' {
                    j += 1;
                }
                if j >= bytes.len() {
                    return None;
                }
                if bytes[j] == b'L' {
                    while j < bytes.len() && bytes[j] != b';' {
                        j += 1;
                    }
                    if j >= bytes.len() {
                        return None;
                    }
                } else if !matches!(
                    bytes[j],
                    b'B' | b'C' | b'D' | b'F' | b'I' | b'J' | b'S' | b'Z'
                ) {
                    return None;
                }
                params.push(ParamSlot {
                    local_slot: slot,
                    kind: ParamKind::Ref,
                });
                slot += 1;
                i = j + 1;
                continue;
            }
            _ => return None,
        };
        params.push(ParamSlot {
            local_slot: slot,
            kind,
        });
        slot += width;
        i += 1;
    }
    if i >= bytes.len() || bytes[i] != b')' {
        return None;
    }
    Some((params, slot))
}

impl AbstractCompiler for C2Compiler {
    fn compiler_type(&self) -> CompilerType {
        CompilerType::C2
    }

    fn supports_level(&self, level: CompLevel) -> bool {
        level == CompLevel::FullOptimization
    }

    fn compile_method(&mut self, task: &CompileTask) -> Result<CompileOutcome, CompileError> {
        let method = task.method_obj.as_ref().ok_or_else(|| {
            CompileError::new(
                FailureReason::Unresolved,
                "missing Method handle",
                CompLevel::FullOptimization,
            )
        })?;
        let bytecode = method.bytecodes();
        if bytecode.is_empty() {
            return Err(CompileError::new(
                FailureReason::MethodNotCompilable,
                "empty bytecode",
                CompLevel::FullOptimization,
            ));
        }
        // JVM25_C2_SKIP: comma-separated class-name prefixes excluded from
        // C2 (they fall back to the next tier).  Diagnostic/workaround knob.
        if let Ok(skip) = std::env::var("JVM25_C2_SKIP") {
            let cls = task.method.class_name.as_str();
            if skip
                .split(',')
                .any(|p| !p.is_empty() && cls.starts_with(p))
            {
                return Err(CompileError::new(
                    FailureReason::Unsupported,
                    format!("class {} excluded by JVM25_C2_SKIP", cls),
                    CompLevel::FullOptimization,
                ));
            }
        }
        let descriptor = task.method.descriptor.as_str();
        if !crate::share::jitruntime::signature_supported(descriptor.as_bytes(), method.is_static())
        {
            return Err(CompileError::new(
                FailureReason::Unsupported,
                format!("signature {} outside executable subset", descriptor),
                CompLevel::FullOptimization,
            ));
        }
        let is_osr = task.is_osr();
        let (params, param_slots) = if is_osr {
            // OSR entry reads locals/stack from the marshal buffer in
            // rcx; local slot 0 of the frame reserves the buffer ptr.
            (Vec::new(), 1usize)
        } else {
            parse_params(descriptor, method.is_static()).ok_or_else(|| {
                CompileError::new(
                    FailureReason::Unsupported,
                    format!("unsupported signature {}", descriptor),
                    CompLevel::FullOptimization,
                )
            })?
        };
        let handlers: Vec<ExceptionHandler> = method
            .const_method()
            .exception_table()
            .iter()
            .map(|e| ExceptionHandler {
                start_pc: e.start_pc as u32,
                end_pc: e.end_pc as u32,
                handler_pc: e.handler_pc as u32,
                catch_type: e.catch_type as u32,
            })
            .collect();
        // Typed catches dispatch through per-handler InstanceOf checks
        // in the emitted code; each catch_type CP index resolves to a
        // SiteInfo carrying the exception class's internal name.
        let method_code = MethodCode {
            name: task.method.method_name.as_str(),
            max_locals: method.max_locals() as usize,
            max_stack: method.max_stack() as usize,
            param_slots,
            code: bytecode,
            handlers: &handlers,
        };
        let mut sites: std::collections::HashMap<u16, super::builder::SiteInfo> =
            std::collections::HashMap::new();
        let mut constants: std::collections::HashMap<u16, super::builder::ConstVal> =
            std::collections::HashMap::new();
        let opt_klass = crate::share::runtime::threading::jvm_loader().and_then(|loader| {
            loader
                .classes
                .borrow()
                .get(task.method.class_name.as_bytes())
                .cloned()
        });
        if let Some(klass) = opt_klass {
            sites = super::builder::resolve_sites(&klass, bytecode);
            for idx in crate::share::c1::c1_GraphBuilder::ldc_cp_indices(bytecode) {
                if idx > u16::MAX as u32 {
                    continue;
                }
                let Ok(c) = klass.constant(idx as u16) else {
                    continue;
                };
                let v = match c {
                    crate::share::classfile::classFileParser::Constant::Integer(v) => {
                        super::builder::ConstVal::Int(*v)
                    }
                    crate::share::classfile::classFileParser::Constant::Long(v) => {
                        super::builder::ConstVal::Long(*v)
                    }
                    crate::share::classfile::classFileParser::Constant::Float(v) => {
                        super::builder::ConstVal::Float(*v)
                    }
                    crate::share::classfile::classFileParser::Constant::Double(v) => {
                        super::builder::ConstVal::Double(*v)
                    }
                    crate::share::classfile::classFileParser::Constant::String(str_idx) => {
                        if let Ok(bytes) = klass.utf8(*str_idx) {
                            let text = String::from_utf8_lossy(bytes).into_owned();
                            sites.insert(
                                idx as u16,
                                super::builder::SiteInfo {
                                    class: text,
                                    name: String::new(),
                                    desc: "Ljava/lang/String;".to_owned(),
                                },
                            );
                        }
                        continue;
                    }
                    crate::share::classfile::classFileParser::Constant::Class(cls_idx) => {
                        if let Ok(bytes) = klass.utf8(*cls_idx) {
                            let name = String::from_utf8_lossy(bytes).into_owned();
                            sites.insert(
                                idx as u16,
                                super::builder::SiteInfo {
                                    class: name,
                                    name: String::new(),
                                    desc: "Ljava/lang/Class;".to_owned(),
                                },
                            );
                        }
                        continue;
                    }
                    _ => continue,
                };
                constants.insert(idx as u16, v);
            }
            // Typed-catch sites: catch_type is a CP index of a Class
            // constant; expose its internal name through the same
            // SiteInfo channel field/method sites use.
            for h in &handlers {
                let cp = h.catch_type;
                if cp == 0 || cp > u16::MAX as u32 {
                    continue;
                }
                let cp = cp as u16;
                if sites.contains_key(&cp) {
                    continue;
                }
                let Ok(crate::share::classfile::classFileParser::Constant::Class(name_idx)) =
                    klass.constant(cp)
                else {
                    continue;
                };
                let Ok(name) = klass.utf8(*name_idx) else {
                    continue;
                };
                sites.insert(
                    cp,
                    super::builder::SiteInfo {
                        class: String::from_utf8_lossy(name).into_owned(),
                        name: String::new(),
                        desc: String::new(),
                    },
                );
            }
        }
        if let Some(md) = &task.jit_metadata {
            for (idx, s) in &md.sites {
                if *idx <= u16::MAX as u32 {
                    sites
                        .entry(*idx as u16)
                        .or_insert_with(|| super::builder::SiteInfo {
                            class: s.class.clone(),
                            name: s.name.clone(),
                            desc: s.desc.clone(),
                        });
                }
            }
        }
        let empty_fields: std::collections::HashMap<u16, super::builder::FieldAccess> =
            std::collections::HashMap::new();
        let empty_methods: std::collections::HashMap<u16, super::builder::MethodAccess> =
            std::collections::HashMap::new();
        let ctx = BuilderContext {
            fields: &empty_fields,
            methods: &empty_methods,
            constants: &constants,
            sites: &sites,
        };
        let enable_inline_fast = std::env::var_os("JVM25_NO_INLINE_FAST").is_none();
        let fast_field_layout = if enable_inline_fast {
            crate::share::runtime::threading::jvm_loader_ref().map(|loader| {
                let (obj_ptrs_addr, obj_len_addr) = loader.obj_arena_ptrs();
                let (oop_size, fields_ptr_offset, value_size) =
                    crate::share::oops::instanceOop::InstanceOop::fast_field_layout();
                super::codegen::FastFieldLayout {
                    obj_ptrs_addr,
                    obj_len_addr,
                    oop_size,
                    fields_ptr_offset,
                    value_size,
                    cached_idx_offset: std::mem::offset_of!(
                        crate::share::c1::c1_LIR::StubSite,
                        cached_field_index
                    ) as i32,
                    cached_klass_offset: std::mem::offset_of!(
                        crate::share::c1::c1_LIR::StubSite,
                        cached_klass_ptr
                    ) as i32,
                }
            })
        } else {
            None
        };
        let fast_array_layout = if enable_inline_fast {
            crate::share::runtime::threading::jvm_loader_ref().map(|loader| {
                let (arr_ptrs_addr, arr_len_addr) = loader.arr_arena_ptrs();
                let (obj_arr_ptrs_addr, obj_arr_len_addr) = loader.obj_arr_arena_ptrs();
                let (type_arr_size, type_arr_ptr_offset, type_arr_len_offset) =
                    crate::share::oops::typeArrayOop::TypeArrayOop::fast_array_layout();
                let (obj_arr_size, obj_arr_ptr_offset, obj_arr_len_offset) =
                    crate::share::oops::objArrayOop::ObjArrayOop::fast_array_layout();
                super::codegen::FastArrayLayout {
                    arr_ptrs_addr,
                    arr_len_addr,
                    type_arr_size,
                    type_arr_ptr_offset,
                    type_arr_len_offset,
                    obj_arr_ptrs_addr,
                    obj_arr_len_addr,
                    obj_arr_size,
                    obj_arr_ptr_offset,
                    obj_arr_len_offset,
                    value_size: std::mem::size_of::<
                        crate::share::interpreter::bytecodeInterpreter::Value<'static>,
                    >(),
                }
            })
        } else {
            None
        };
        let options = BackendOptions {
            stubs: crate::share::jitruntime::stub_map(),
            stubs_no_unwind: crate::share::jitruntime::stub_map_no_unwind(),
            params,
            emit_safepoints: true,
            obj_layout: ObjLayoutMode::Uncompressed,
            osr: is_osr,
            fast_field_layout,
            fast_array_layout,
            gc_pending_addr: crate::share::memory::heap::gc_pending_addr(),
        };
        let mut compile = if is_osr {
            let spec = task.osr_frame.as_ref().map(|f| {
                super::builder::OsrSpec {
                    entry_bci: task.osr_bci.max(0) as u32,
                    local_kinds: f.local_kinds.clone(),
                    stack_kinds: f.stack_kinds.clone(),
                }
            });
            match spec {
                Some(s) => Compile::compile_osr(&method_code, &ctx, &s),
                None => {
                    return Err(CompileError::unsupported(
                        "OSR compile without frame snapshot",
                        CompLevel::FullOptimization,
                    ));
                }
            }
        } else {
            Compile::compile(&method_code, &ctx)
        };
        if let Some(build) = &compile.build
            && !build.unsupported.is_empty()
        {
            return Err(CompileError::new(
                FailureReason::Unsupported,
                format!(
                    "unsupported bytecodes: {}",
                    build.unsupported.join("; ")
                ),
                CompLevel::FullOptimization,
            ));
        }
        let emitted = compile
            .backend(&method_code, &ctx, &options)
            .map_err(|e| match e {
                BackendError::MissingRuntimeStub(_) => CompileError::new(
                    FailureReason::Unresolved,
                    e.to_string(),
                    CompLevel::FullOptimization,
                ),
                BackendError::Unsupported(_) => CompileError::new(
                    FailureReason::Unsupported,
                    e.to_string(),
                    CompLevel::FullOptimization,
                ),
                other => CompileError::new(
                    FailureReason::InternalError,
                    other.to_string(),
                    CompLevel::FullOptimization,
                ),
            })?;
        self.compiled_methods += 1;
        if let Ok(filter) = std::env::var("JVM25_DUMP_C2")
            && method_code.name == filter
        {
            eprintln!(
                "[c2-code] {} frame={}",
                method_code.name,
                emitted.frame_size
            );
            for (i, chunk) in emitted.code.chunks(16).enumerate() {
                eprint!("  {:04x} ", i * 16);
                for b in chunk {
                    eprint!("{b:02x} ");
                }
                eprintln!();
            }
        }
        Ok(CompileOutcome {
            code_bytes: emitted.code,
            frame_size: emitted.frame_size,
            pc_descs: emitted.pc_descs,
            scopes: Vec::new(),
            scope_data: Vec::new(),
            exception_table: Default::default(),
            pc_handlers: Default::default(),
            oop_maps: Default::default(),
            num_inlined_bytecodes: 0,
        })
    }
}
