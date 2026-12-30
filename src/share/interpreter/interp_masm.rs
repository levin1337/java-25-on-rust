/*
 * Port of OpenJDK 25 HotSpot InterpreterMacroAssembler
 * (share/interpreter/interp_masm.hpp + cpu/x86/interp_masm_x86.hpp / .cpp)
 *
 * Implements the x86_64 template interpreter macro assembler on top of
 * `crate::share::asm::macro_assembler::MacroAssembler`:
 *   - Expression stack push/pop for all TosState types + VM leaf calls
 *   - Frame, locals, constant pool, method, and bcp register accessors
 *   - Bytecode dispatch sequences (active / normal / custom table)
 *   - Fast-path monitor lock/unlock, invocation/backedge counters,
 *     MethodData profiling, oop/FPU verification, and JVMTI method
 *     entry/exit notifications.
 */

#![allow(non_snake_case)]

use std::ops::{Deref, DerefMut};

use crate::share::asm::assembler::AssemblerError;
use crate::share::asm::code_buffer::CodeBuffer;
use crate::share::asm::macro_assembler::{CallTarget, MacroAssembler};
use crate::share::asm::register::{
    ConditionCode, FloatRegister, OperandSize, Register, Scale,
};
use crate::share::asm::x86_64::{Address, RmOperand, ShiftCount};
use crate::share::interpreter::bytecodes::Code as Bytecode;
use crate::share::interpreter::templateTable::TosState;

// ---------------------------------------------------------------------------
// HotSpot x86_64 interpreter register assignments
// ---------------------------------------------------------------------------

/// Dedicated x86_64 register assignments used by the HotSpot template
/// interpreter (mirrors `cpu/x86/register_x86.hpp` & `interp_masm_x86.hpp`).
pub mod regs {
    use crate::share::asm::register::{FloatRegister, Register};

    /// Frame pointer (`rbp`).
    pub const RFP: Register = Register::RBP;
    /// Expression stack pointer (`rsp`).
    pub const RESP: Register = Register::RSP;
    /// Bytecode pointer (`r13`).
    pub const RBCP: Register = Register::R13;
    /// Locals base pointer (`r14`, points to local 0; locals grow downward).
    pub const RLOCALS: Register = Register::R14;
    /// Current `JavaThread*` (`r15`).
    pub const RTHREAD: Register = Register::R15;
    /// `Method*` / next-bytecode dispatch index (`rbx`).
    pub const RMETHOD: Register = Register::RBX;
    /// Dispatch table pointer / scratch 1 (`r10`).
    pub const RDISPATCH: Register = Register::R10;
    /// Scratch register 1 (`r10`).
    pub const RSCRATCH1: Register = Register::R10;
    /// Scratch register 2 (`r11`).
    pub const RSCRATCH2: Register = Register::R11;
    /// Integer / long / object Top-of-Stack cache (`rax`).
    pub const RTOS: Register = Register::RAX;
    /// Float / double Top-of-Stack cache (`xmm0`).
    pub const FTOS: FloatRegister = FloatRegister::XMM0;
}

// ---------------------------------------------------------------------------
// HotSpot x86_64 interpreter frame layout offsets (bytes from rbp)
// ---------------------------------------------------------------------------

/// Byte offsets relative to `rbp` in an x86_64 HotSpot interpreter frame
/// (mirrors `frame::interpreter_frame_*_offset * wordSize`).
pub mod frame_offsets {
    pub const WORD_SIZE: i64 = 8;
    pub const STACK_ELEMENT_SIZE: i64 = 8;

    /// Saved sender `rbp` at `[rbp + 0]`.
    pub const LINK: i64 = 0;
    /// Return PC at `[rbp + 8]`.
    pub const RETURN_ADDR: i64 = WORD_SIZE;
    /// Caller's `rsp` before argument/frame adjustment (`rbp - 8`).
    pub const SENDER_SP: i64 = -1 * WORD_SIZE;
    /// Saved `rsp` across interpreter calls (`rbp - 16`).
    pub const LAST_SP: i64 = -2 * WORD_SIZE;
    /// `Method*` (`rbp - 24`).
    pub const METHOD: i64 = -3 * WORD_SIZE;
    /// Class mirror oop keeping klass alive (`rbp - 32`).
    pub const MIRROR: i64 = -4 * WORD_SIZE;
    /// `MethodData*` current profile pointer (`rbp - 40`).
    pub const MDP: i64 = -5 * WORD_SIZE;
    /// `ConstantPoolCache*` (`rbp - 48`).
    pub const CACHE: i64 = -6 * WORD_SIZE;
    /// Pointer to local 0 (`rbp - 56`).
    pub const LOCALS: i64 = -7 * WORD_SIZE;
    /// Saved `bcp` across VM calls (`rbp - 64`).
    pub const BCP: i64 = -8 * WORD_SIZE;
    /// Initial expression stack pointer / monitor block bottom (`rbp - 72`).
    pub const INITIAL_SP: i64 = -9 * WORD_SIZE;
}

// ---------------------------------------------------------------------------
// HotSpot metadata / runtime struct field offsets (64-bit)
// ---------------------------------------------------------------------------

/// Field offsets in HotSpot runtime and metadata structures referenced by
/// generated interpreter codelets.
pub mod offsets {
    /// `Method::_const` (`ConstMethod*`).
    pub const METHOD_CONST: i64 = 0x08;
    /// `Method::_method_counters` (`MethodCounters*`).
    pub const METHOD_COUNTERS: i64 = 0x18;
    /// `ConstMethod::_constants` (`ConstantPool*`).
    pub const CONST_METHOD_CONSTANTS: i64 = 0x08;
    /// `ConstantPoolCache::_constant_pool` (`ConstantPool*`).
    pub const CP_CACHE_CONSTANT_POOL: i64 = 0x08;
    /// `ConstantPool::_tags` (`Array<u1>*`).
    pub const CP_TAGS: i64 = 0x08;

    /// `MethodCounters::_invocation_counter` (32-bit `InvocationCounter`).
    pub const INVOCATION_COUNTER: i64 = 0x00;
    /// `MethodCounters::_backedge_counter` (32-bit `InvocationCounter`).
    pub const BACKEDGE_COUNTER: i64 = 0x04;
    /// `InvocationCounter::count_increment` (`1 << count_shift`, `count_shift = 1`).
    pub const COUNTER_INCREMENT: i64 = 2;
    /// Mask clearing status bits in `InvocationCounter`.
    pub const COUNTER_MASK: i64 = !1;

    /// `oopDesc::_mark` (`markWord`).
    pub const OOP_MARK: i64 = 0x00;
    /// `oopDesc::_metadata._klass` (`Klass*`).
    pub const OOP_KLASS: i64 = 0x08;
    /// `markWord::unlocked_value` (low bits = `01`).
    pub const MARK_UNLOCKED_VALUE: i64 = 0x01;

    /// `BasicObjectLock::_lock` (`BasicLock::_displaced_header`).
    pub const BASIC_OBJECT_LOCK_LOCK: i64 = 0x00;
    /// `BasicObjectLock::_obj` (`oop`).
    pub const BASIC_OBJECT_LOCK_OBJ: i64 = 0x08;

    /// `DataLayout::_header._struct._flags` byte offset.
    pub const DATA_LAYOUT_FLAGS: i64 = 0x01;
    /// `BitData::null_seen_byte_constant()` flag bit.
    pub const NULL_SEEN_FLAG: i64 = 0x01;
    /// `BranchData::taken_offset()` (64-bit counter).
    pub const BRANCH_DATA_TAKEN: i64 = 0x08;
    /// `BranchData::not_taken_offset()` (64-bit counter).
    pub const BRANCH_DATA_NOT_TAKEN: i64 = 0x10;
    /// `BranchData::displacement_offset()` (64-bit mdp delta).
    pub const BRANCH_DATA_DISPLACEMENT: i64 = 0x18;
    /// `ReceiverTypeData` first `(receiver, count)` row offset.
    pub const RECEIVER_TYPE_ROW0_KLASS: i64 = 0x10;
    pub const RECEIVER_TYPE_ROW0_COUNT: i64 = 0x18;
    pub const RECEIVER_TYPE_ROW_STRIDE: i64 = 0x10;
    pub const RECEIVER_TYPE_ROW_LIMIT: usize = 2;
    /// `ReceiverTypeData::nonprofiled_count` / next-data displacement.
    pub const RECEIVER_TYPE_DATA_SIZE: i64 = 0x30;

    /// `JavaThread::_polling_page` / safepoint poll address offset in `r15_thread`.
    pub const THREAD_POLLING_WORD: i64 = 0x38;
    /// `JavaThread::_pending_exception` offset in `r15_thread`.
    pub const THREAD_PENDING_EXCEPTION: i64 = 0x08;
}

/// Optional symbolic dispatch table addresses used by `dispatch_only*`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DispatchTables {
    /// Base address of `TemplateInterpreter::_active_table` (0 => symbolic external reloc).
    pub active_table: u64,
    /// Base address of `TemplateInterpreter::_normal_table` (0 => symbolic external reloc).
    pub normal_table: u64,
}

/// `InterpreterMacroAssembler`: x86_64 template interpreter code generator
/// wrapping `MacroAssembler`.
pub struct InterpreterMacroAssembler {
    pub masm: MacroAssembler,
    /// When true, `verify_oop` emits a runtime verification call for `Atos`.
    pub verify_oops: bool,
    /// Configured dispatch table base addresses (0 emits an external reloc).
    pub dispatch_tables: DispatchTables,
}

impl Deref for InterpreterMacroAssembler {
    type Target = MacroAssembler;
    fn deref(&self) -> &MacroAssembler {
        &self.masm
    }
}

impl DerefMut for InterpreterMacroAssembler {
    fn deref_mut(&mut self) -> &mut MacroAssembler {
        &mut self.masm
    }
}

impl InterpreterMacroAssembler {
    /// Create an `InterpreterMacroAssembler` backed by an existing `CodeBuffer`.
    pub fn new(code: CodeBuffer) -> Self {
        Self {
            masm: MacroAssembler::new(code),
            verify_oops: false,
            dispatch_tables: DispatchTables::default(),
        }
    }

    /// Create an `InterpreterMacroAssembler` with a fresh `CodeBuffer` of `capacity` bytes.
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            masm: MacroAssembler::with_capacity(capacity),
            verify_oops: false,
            dispatch_tables: DispatchTables::default(),
        }
    }

    /// Enable or disable `verify_oop` code emission (mirrors `-XX:+VerifyOops`).
    pub fn set_verify_oops(&mut self, enable: bool) {
        self.verify_oops = enable;
    }

    /// Configure explicit dispatch table addresses (non-zero emits `movabs`;
    /// 0 emits an external symbol relocation).
    pub fn set_dispatch_tables(&mut self, tables: DispatchTables) {
        self.dispatch_tables = tables;
    }

    /// Slice of emitted instruction bytes in the primary `insts` section.
    pub fn code_bytes(&self) -> &[u8] {
        self.masm.asm.code.insts.code()
    }

    /// Address of a bytecode operand at `rbcp + offset`.
    #[inline]
    pub fn at_bcp(offset: i32) -> Address {
        Address::base_disp(regs::RBCP, offset as i64)
    }

    // -----------------------------------------------------------------------
    // Expression stack operations
    // -----------------------------------------------------------------------

    /// `push_i(Register r = rax)`: push a 32-bit int (zero-extended slot) onto
    /// the interpreter expression stack.
    ///
    /// Emits: `push r` (x86_64 64-bit stack slot; upper 32 bits ignored by `pop_i`).
    pub fn push_i(&mut self, r: Register) -> Result<(), AssemblerError> {
        self.masm.asm.push(r)
    }

    /// `push_l(Register r = rax)`: push a 64-bit long occupying two expression
    /// stack slots (16 bytes), matching HotSpot x86_64 `interp_masm_x86.cpp`:
    ///   `sub rsp, 16`
    ///   `mov [rsp], r`
    ///   `mov qword [rsp + 8], 0`
    pub fn push_l(&mut self, r: Register) -> Result<(), AssemblerError> {
        self.masm.asm.sub_imm(
            RmOperand::Reg(regs::RESP),
            2 * frame_offsets::STACK_ELEMENT_SIZE,
            OperandSize::Size8,
        )?;
        self.masm
            .asm
            .movq_store(RmOperand::Mem(Address::ind(regs::RESP)), r)?;
        self.masm.asm.mov_imm_mem(
            OperandSize::Size8,
            RmOperand::Mem(Address::base_disp(
                regs::RESP,
                frame_offsets::STACK_ELEMENT_SIZE,
            )),
            0,
        )
    }

    /// `push_f(XMMRegister reg = xmm0)`: push a 32-bit float onto the
    /// expression stack (one 8-byte slot):
    ///   `sub rsp, 8`
    ///   `movss [rsp], reg`
    pub fn push_f(&mut self, reg: FloatRegister) -> Result<(), AssemblerError> {
        self.masm.asm.sub_imm(
            RmOperand::Reg(regs::RESP),
            frame_offsets::STACK_ELEMENT_SIZE,
            OperandSize::Size8,
        )?;
        self.masm
            .asm
            .movss_store(RmOperand::Mem(Address::ind(regs::RESP)), reg)
    }

    /// `push_d(XMMRegister reg = xmm0)`: push a 64-bit double onto the
    /// expression stack (two 8-byte slots = 16 bytes):
    ///   `sub rsp, 16`
    ///   `movsd [rsp], reg`
    pub fn push_d(&mut self, reg: FloatRegister) -> Result<(), AssemblerError> {
        self.masm.asm.sub_imm(
            RmOperand::Reg(regs::RESP),
            2 * frame_offsets::STACK_ELEMENT_SIZE,
            OperandSize::Size8,
        )?;
        self.masm
            .asm
            .movsd_store(RmOperand::Mem(Address::ind(regs::RESP)), reg)
    }

    /// `push_ptr(Register r = rax)`: push a 64-bit pointer / oop onto the
    /// expression stack (`push r`).
    pub fn push_ptr(&mut self, r: Register) -> Result<(), AssemblerError> {
        self.masm.asm.push(r)
    }

    /// `push(TosState state)`: push the cached top-of-stack register for `state`
    /// onto the expression stack.
    pub fn push(&mut self, state: TosState) -> Result<(), AssemblerError> {
        match state {
            TosState::Btos
            | TosState::Ztos
            | TosState::Ctos
            | TosState::Stos
            | TosState::Itos => self.push_i(regs::RTOS),
            TosState::Ltos => self.push_l(regs::RTOS),
            TosState::Ftos => self.push_f(regs::FTOS),
            TosState::Dtos => self.push_d(regs::FTOS),
            TosState::Atos => self.push_ptr(regs::RTOS),
            TosState::Vtos => Ok(()),
        }
    }

    /// `pop_i(Register r = rax)`: pop a 32-bit int from the expression stack
    /// (zero-extending into 64-bit `r`):
    ///   `movl r, [rsp]`
    ///   `add rsp, 8`
    pub fn pop_i(&mut self, r: Register) -> Result<(), AssemblerError> {
        self.masm
            .asm
            .movl(r, RmOperand::Mem(Address::ind(regs::RESP)))?;
        self.masm.asm.add_imm(
            RmOperand::Reg(regs::RESP),
            frame_offsets::STACK_ELEMENT_SIZE,
            OperandSize::Size8,
        )
    }

    /// `pop_l(Register r = rax)`: pop a 64-bit long (two slots = 16 bytes):
    ///   `movq r, [rsp]`
    ///   `add rsp, 16`
    pub fn pop_l(&mut self, r: Register) -> Result<(), AssemblerError> {
        self.masm
            .asm
            .movq(r, RmOperand::Mem(Address::ind(regs::RESP)))?;
        self.masm.asm.add_imm(
            RmOperand::Reg(regs::RESP),
            2 * frame_offsets::STACK_ELEMENT_SIZE,
            OperandSize::Size8,
        )
    }

    /// `pop_f(XMMRegister reg = xmm0)`: pop a 32-bit float (one slot = 8 bytes):
    ///   `movss reg, [rsp]`
    ///   `add rsp, 8`
    pub fn pop_f(&mut self, reg: FloatRegister) -> Result<(), AssemblerError> {
        self.masm
            .asm
            .movss(reg, RmOperand::Mem(Address::ind(regs::RESP)))?;
        self.masm.asm.add_imm(
            RmOperand::Reg(regs::RESP),
            frame_offsets::STACK_ELEMENT_SIZE,
            OperandSize::Size8,
        )
    }

    /// `pop_d(XMMRegister reg = xmm0)`: pop a 64-bit double (two slots = 16 bytes):
    ///   `movsd reg, [rsp]`
    ///   `add rsp, 16`
    pub fn pop_d(&mut self, reg: FloatRegister) -> Result<(), AssemblerError> {
        self.masm
            .asm
            .movsd(reg, RmOperand::Mem(Address::ind(regs::RESP)))?;
        self.masm.asm.add_imm(
            RmOperand::Reg(regs::RESP),
            2 * frame_offsets::STACK_ELEMENT_SIZE,
            OperandSize::Size8,
        )
    }

    /// `pop_ptr(Register r = rax)`: pop a 64-bit pointer / oop (`pop r`).
    pub fn pop_ptr(&mut self, r: Register) -> Result<(), AssemblerError> {
        self.masm.asm.pop(r)
    }

    /// `pop(TosState state)`: pop into the cached top-of-stack register for `state`.
    pub fn pop(&mut self, state: TosState) -> Result<(), AssemblerError> {
        match state {
            TosState::Btos
            | TosState::Ztos
            | TosState::Ctos
            | TosState::Stos
            | TosState::Itos => self.pop_i(regs::RTOS),
            TosState::Ltos => self.pop_l(regs::RTOS),
            TosState::Ftos => self.pop_f(regs::FTOS),
            TosState::Dtos => self.pop_d(regs::FTOS),
            TosState::Atos => self.pop_ptr(regs::RTOS),
            TosState::Vtos => Ok(()),
        }
    }

    /// `pop_and_check_object(Register r)`: pop an object reference into `r`,
    /// verify it (when `verify_oops` is enabled), and emit a null check.
    /// When `null_throw_stub` is `Some`, emits an explicit null check calling
    /// the stub; when `None`, emits an implicit null-check probe load at offset 0.
    pub fn pop_and_check_object(
        &mut self,
        r: Register,
        null_throw_stub: Option<CallTarget>,
    ) -> Result<(), AssemblerError> {
        self.pop_ptr(r)?;
        self.verify_oop(r, TosState::Atos)?;
        self.masm.null_check(r, 0, regs::RSCRATCH1, null_throw_stub)
    }

    /// `super_call_VM_leaf`: move up to 4 register arguments into the C ABI
    /// argument registers (Microsoft x64 on Windows, System V AMD64 elsewhere)
    /// and invoke `entry_point` via `call_VM_leaf_base`.
    pub fn super_call_VM_leaf(
        &mut self,
        entry_point: CallTarget,
        args: &[Register],
    ) -> Result<(), AssemblerError> {
        let abi_regs: &[Register] = if cfg!(windows) {
            &Register::WIN64_ARG_REGS
        } else {
            &Register::C_ARG_REGS
        };
        if args.len() > abi_regs.len() {
            return Err(AssemblerError::InvalidOperand(format!(
                "super_call_VM_leaf: too many register args ({} > {})",
                args.len(),
                abi_regs.len()
            )));
        }
        // Move arguments into C ABI registers (skipping no-op self moves).
        for (i, &src) in args.iter().enumerate() {
            let dst = abi_regs[i];
            if src != dst {
                self.masm.asm.mov_reg_reg(OperandSize::Size8, dst, src)?;
            }
        }
        self.call_VM_leaf_base(entry_point, args.len())
    }

    /// `call_VM_leaf_base`: low-level leaf VM call from interpreter code.
    /// Saves `bcp`, aligns/reserves Win64 shadow space (32 bytes on Windows,
    /// 0 on SysV), calls `entry_point`, releases shadow space, and restores
    /// `bcp` and `locals`.
    pub fn call_VM_leaf_base(
        &mut self,
        entry_point: CallTarget,
        number_of_arguments: usize,
    ) -> Result<(), AssemblerError> {
        let _ = number_of_arguments;
        self.save_bcp()?;
        if cfg!(windows) {
            self.masm.allocate_stack(crate::share::asm::x86_64::win64::SHADOW_SPACE)?;
        }
        self.masm.call_vm_leaf(entry_point)?;
        if cfg!(windows) {
            self.masm.free_stack(crate::share::asm::x86_64::win64::SHADOW_SPACE)?;
        }
        self.restore_bcp()?;
        self.restore_locals()
    }

    // -----------------------------------------------------------------------
    // Frame / locals / constant pool / method / bcp register accessors
    // -----------------------------------------------------------------------

    /// Save `rbcp` (`r13`) into the interpreter frame slot `[rbp + BCP]`.
    pub fn save_bcp(&mut self) -> Result<(), AssemblerError> {
        self.masm.asm.movq_store(
            RmOperand::Mem(Address::base_disp(regs::RFP, frame_offsets::BCP)),
            regs::RBCP,
        )
    }

    /// Restore `rbcp` (`r13`) from the interpreter frame slot `[rbp + BCP]`.
    pub fn restore_bcp(&mut self) -> Result<(), AssemblerError> {
        self.masm.asm.movq(
            regs::RBCP,
            RmOperand::Mem(Address::base_disp(regs::RFP, frame_offsets::BCP)),
        )
    }

    /// Restore `rlocals` (`r14`) from the interpreter frame slot `[rbp + LOCALS]`.
    pub fn restore_locals(&mut self) -> Result<(), AssemblerError> {
        self.masm.asm.movq(
            regs::RLOCALS,
            RmOperand::Mem(Address::base_disp(regs::RFP, frame_offsets::LOCALS)),
        )
    }

    /// `get_method(Register reg)`: load current `Method*` from `[rbp + METHOD]`.
    pub fn get_method(&mut self, reg: Register) -> Result<(), AssemblerError> {
        self.masm.asm.movq(
            reg,
            RmOperand::Mem(Address::base_disp(regs::RFP, frame_offsets::METHOD)),
        )
    }

    /// `get_constant_pool_cache(Register reg)`: load `ConstantPoolCache*` from
    /// `[rbp + CACHE]`.
    pub fn get_constant_pool_cache(&mut self, reg: Register) -> Result<(), AssemblerError> {
        self.masm.asm.movq(
            reg,
            RmOperand::Mem(Address::base_disp(regs::RFP, frame_offsets::CACHE)),
        )
    }

    /// `get_constant_pool(Register reg)`: load `ConstantPool*` via
    /// `Method* -> ConstMethod* -> ConstantPool*`:
    ///   `movq reg, [rbp + METHOD]`
    ///   `movq reg, [reg + METHOD_CONST]`
    ///   `movq reg, [reg + CONST_METHOD_CONSTANTS]`
    pub fn get_constant_pool(&mut self, reg: Register) -> Result<(), AssemblerError> {
        self.get_method(reg)?;
        self.masm.asm.movq(
            reg,
            RmOperand::Mem(Address::base_disp(reg, offsets::METHOD_CONST)),
        )?;
        self.masm.asm.movq(
            reg,
            RmOperand::Mem(Address::base_disp(reg, offsets::CONST_METHOD_CONSTANTS)),
        )
    }

    /// `get_cpool_and_tags(Register cpool, Register tags)`: load `ConstantPool*`
    /// into `cpool` and its `_tags` array pointer into `tags`.
    pub fn get_cpool_and_tags(
        &mut self,
        cpool: Register,
        tags: Register,
    ) -> Result<(), AssemblerError> {
        self.get_constant_pool(cpool)?;
        self.masm.asm.movq(
            tags,
            RmOperand::Mem(Address::base_disp(cpool, offsets::CP_TAGS)),
        )
    }

    /// `get_dispatch()`: load the active dispatch table address into
    /// `RDISPATCH` (`r10`).
    pub fn get_dispatch(&mut self) -> Result<(), AssemblerError> {
        if self.dispatch_tables.active_table != 0 {
            self.masm.asm.mov_imm_reg(
                OperandSize::Size8,
                self.dispatch_tables.active_table,
                regs::RDISPATCH,
            )
        } else {
            self.masm.asm.mov_imm64_external(
                regs::RDISPATCH,
                "TemplateInterpreter::_active_table",
                0,
            )
        }
    }

    /// Local variable address helper: `[rlocals + index * 8 + disp]`.
    /// Following HotSpot x86_64 convention (`locals_index`), `index` holds the
    /// negated local slot index (since locals grow downward from `r14`).
    #[inline]
    fn local_addr(index: Register, disp: i64) -> Address {
        Address::base_index_scale_disp(regs::RLOCALS, index, Scale::S8, disp)
    }

    /// `load_local_int(Register dst, Register index)`:
    ///   `movl dst, [rlocals + index * 8]`
    pub fn load_local_int(
        &mut self,
        dst: Register,
        index: Register,
    ) -> Result<(), AssemblerError> {
        self.masm
            .asm
            .movl(dst, RmOperand::Mem(Self::local_addr(index, 0)))
    }

    /// `load_local_long(Register dst, Register index)`:
    /// A 2-slot long occupies `[rlocals + index*8 - 8 .. rlocals + index*8]`.
    ///   `movq dst, [rlocals + index * 8 - 8]`
    pub fn load_local_long(
        &mut self,
        dst: Register,
        index: Register,
    ) -> Result<(), AssemblerError> {
        self.masm.asm.movq(
            dst,
            RmOperand::Mem(Self::local_addr(index, -frame_offsets::WORD_SIZE)),
        )
    }

    /// `load_local_ptr(Register dst, Register index)`:
    ///   `movq dst, [rlocals + index * 8]`
    pub fn load_local_ptr(
        &mut self,
        dst: Register,
        index: Register,
    ) -> Result<(), AssemblerError> {
        self.masm
            .asm
            .movq(dst, RmOperand::Mem(Self::local_addr(index, 0)))
    }

    /// `load_local_float(FloatRegister dst, Register index)`:
    ///   `movss dst, [rlocals + index * 8]`
    pub fn load_local_float(
        &mut self,
        dst: FloatRegister,
        index: Register,
    ) -> Result<(), AssemblerError> {
        self.masm
            .asm
            .movss(dst, RmOperand::Mem(Self::local_addr(index, 0)))
    }

    /// `load_local_double(FloatRegister dst, Register index)`:
    ///   `movsd dst, [rlocals + index * 8 - 8]`
    pub fn load_local_double(
        &mut self,
        dst: FloatRegister,
        index: Register,
    ) -> Result<(), AssemblerError> {
        self.masm.asm.movsd(
            dst,
            RmOperand::Mem(Self::local_addr(index, -frame_offsets::WORD_SIZE)),
        )
    }

    /// `store_local_int(Register index, Register src)`:
    ///   `movl [rlocals + index * 8], src`
    pub fn store_local_int(
        &mut self,
        index: Register,
        src: Register,
    ) -> Result<(), AssemblerError> {
        self.masm
            .asm
            .movl_store(RmOperand::Mem(Self::local_addr(index, 0)), src)
    }

    /// `store_local_long(Register index, Register src)`:
    ///   `movq [rlocals + index * 8 - 8], src`
    pub fn store_local_long(
        &mut self,
        index: Register,
        src: Register,
    ) -> Result<(), AssemblerError> {
        self.masm.asm.movq_store(
            RmOperand::Mem(Self::local_addr(index, -frame_offsets::WORD_SIZE)),
            src,
        )
    }

    /// `store_local_ptr(Register index, Register src)`:
    ///   `movq [rlocals + index * 8], src`
    pub fn store_local_ptr(
        &mut self,
        index: Register,
        src: Register,
    ) -> Result<(), AssemblerError> {
        self.masm
            .asm
            .movq_store(RmOperand::Mem(Self::local_addr(index, 0)), src)
    }

    /// `store_local_float(Register index, FloatRegister src)`:
    ///   `movss [rlocals + index * 8], src`
    pub fn store_local_float(
        &mut self,
        index: Register,
        src: FloatRegister,
    ) -> Result<(), AssemblerError> {
        self.masm
            .asm
            .movss_store(RmOperand::Mem(Self::local_addr(index, 0)), src)
    }

    /// `store_local_double(Register index, FloatRegister src)`:
    ///   `movsd [rlocals + index * 8 - 8], src`
    pub fn store_local_double(
        &mut self,
        index: Register,
        src: FloatRegister,
    ) -> Result<(), AssemblerError> {
        self.masm.asm.movsd_store(
            RmOperand::Mem(Self::local_addr(index, -frame_offsets::WORD_SIZE)),
            src,
        )
    }

    /// `get_unsigned_2_byte_index_at_bcp(Register reg, int bcp_offset)`:
    /// Load a big-endian (Java-order) unsigned 16-bit index from `[rbcp + bcp_offset]`
    /// and byte-swap it into host (little-endian) order in `reg`:
    ///   `movzx reg32, word [r13 + bcp_offset]`
    ///   `rol reg16, 8`
    pub fn get_unsigned_2_byte_index_at_bcp(
        &mut self,
        reg: Register,
        bcp_offset: i32,
    ) -> Result<(), AssemblerError> {
        self.masm.asm.movzx(
            reg,
            RmOperand::Mem(Self::at_bcp(bcp_offset)),
            OperandSize::Size2,
        )?;
        self.masm
            .asm
            .rol(RmOperand::Reg(reg), ShiftCount::Imm(8), OperandSize::Size2)
    }

    /// `get_index_at_bcp(Register reg, int bcp_offset, size_t index_size)`:
    /// Load a native-order constant-pool-cache / local index of width
    /// `index_size` (1, 2, or 4 bytes) from `[rbcp + bcp_offset]`.
    pub fn get_index_at_bcp(
        &mut self,
        reg: Register,
        bcp_offset: i32,
        index_size: usize,
    ) -> Result<(), AssemblerError> {
        let addr = RmOperand::Mem(Self::at_bcp(bcp_offset));
        match index_size {
            1 => self.masm.asm.movzx(reg, addr, OperandSize::Size1),
            2 => self.masm.asm.movzx(reg, addr, OperandSize::Size2),
            4 => self.masm.asm.movl(reg, addr),
            _ => Err(AssemblerError::InvalidOperand(format!(
                "get_index_at_bcp: unsupported index_size {index_size}"
            ))),
        }
    }

    // -----------------------------------------------------------------------
    // Bytecode dispatch
    // -----------------------------------------------------------------------

    /// `dispatch_prolog(TosState state, int step)`: on x86_64, nothing needs
    /// to be emitted before the template body (mirrors `interp_masm_x86.cpp`).
    pub fn dispatch_prolog(
        &mut self,
        _state: TosState,
        _step: i32,
    ) -> Result<(), AssemblerError> {
        Ok(())
    }

    /// `dispatch_epilog(TosState state, int step)`: emit next-bytecode dispatch
    /// at the end of a template body.
    pub fn dispatch_epilog(
        &mut self,
        state: TosState,
        step: i32,
    ) -> Result<(), AssemblerError> {
        self.dispatch_next(state, step, false)
    }

    /// Helper: compute byte offset of `state`'s 256-entry row inside a
    /// `DispatchTable` (`state_index * 256 * sizeof(address)`).
    #[inline]
    pub fn dispatch_table_row_offset(state: TosState) -> u64 {
        let idx = crate::share::interpreter::templateInterpreter::tos_state_index(state) as u64;
        idx * 256 * (frame_offsets::WORD_SIZE as u64)
    }

    /// `dispatch_base(TosState state, address* table, bool verifyoop, bool generate_poll)`:
    /// Assumes the next bytecode opcode (0..255) is already zero-extended in
    /// `RMETHOD` (`rbx`).
    ///
    /// Emits:
    ///   - optional `verify_oop(RTOS, state)` when `verifyoop && state == Atos`
    ///   - optional safepoint poll (`test byte [r15 + THREAD_POLLING_WORD], 0`)
    ///   - load `table` address into `RDISPATCH` (`r10`)
    ///   - `jmp [r10 + rbx * 8]`
    pub fn dispatch_base(
        &mut self,
        state: TosState,
        table_addr: u64,
        verifyoop: bool,
        generate_poll: bool,
    ) -> Result<(), AssemblerError> {
        if verifyoop {
            self.verify_oop(regs::RTOS, state)?;
        }
        if generate_poll {
            self.masm.safepoint_poll(Address::base_disp(
                regs::RTHREAD,
                offsets::THREAD_POLLING_WORD,
            ))?;
        }
        if table_addr != 0 {
            self.masm
                .asm
                .mov_imm_reg(OperandSize::Size8, table_addr, regs::RDISPATCH)?;
        } else {
            let addend = Self::dispatch_table_row_offset(state) as i32;
            self.masm.asm.mov_imm64_external(
                regs::RDISPATCH,
                "TemplateInterpreter::_active_table",
                addend,
            )?;
        }
        self.masm.asm.jmp_rm(RmOperand::Mem(
            Address::base_index_scale_disp(regs::RDISPATCH, regs::RMETHOD, Scale::S8, 0),
        ))
    }

    /// `dispatch_only(TosState state, bool generate_poll)`: dispatch using the
    /// active dispatch table for `state` without advancing `rbcp`.
    pub fn dispatch_only(
        &mut self,
        state: TosState,
        generate_poll: bool,
    ) -> Result<(), AssemblerError> {
        let addr = if self.dispatch_tables.active_table != 0 {
            self.dispatch_tables.active_table + Self::dispatch_table_row_offset(state)
        } else {
            0
        };
        self.dispatch_base(state, addr, true, generate_poll)
    }

    /// `dispatch_only_normal(TosState state)`: dispatch unconditionally through
    /// `TemplateInterpreter::_normal_table` (bypassing safepoint table).
    pub fn dispatch_only_normal(&mut self, state: TosState) -> Result<(), AssemblerError> {
        self.verify_oop(regs::RTOS, state)?;
        if self.dispatch_tables.normal_table != 0 {
            let addr =
                self.dispatch_tables.normal_table + Self::dispatch_table_row_offset(state);
            self.masm
                .asm
                .mov_imm_reg(OperandSize::Size8, addr, regs::RDISPATCH)?;
        } else {
            let addend = Self::dispatch_table_row_offset(state) as i32;
            self.masm.asm.mov_imm64_external(
                regs::RDISPATCH,
                "TemplateInterpreter::_normal_table",
                addend,
            )?;
        }
        self.masm.asm.jmp_rm(RmOperand::Mem(
            Address::base_index_scale_disp(regs::RDISPATCH, regs::RMETHOD, Scale::S8, 0),
        ))
    }

    /// `dispatch_next(TosState state, int step, bool generate_poll)`:
    /// Load the next bytecode at `[rbcp + step]` into `rbx`, advance `rbcp` by
    /// `step`, and dispatch via the active table for `state`.
    pub fn dispatch_next(
        &mut self,
        state: TosState,
        step: i32,
        generate_poll: bool,
    ) -> Result<(), AssemblerError> {
        self.masm.asm.movzx(
            regs::RMETHOD,
            RmOperand::Mem(Self::at_bcp(step)),
            OperandSize::Size1,
        )?;
        if step != 0 {
            self.masm.asm.add_imm(
                RmOperand::Reg(regs::RBCP),
                step as i64,
                OperandSize::Size8,
            )?;
        }
        self.dispatch_only(state, generate_poll)
    }

    /// `dispatch_via(TosState state, address* table)`: dispatch through an
    /// explicit table address (e.g. wide dispatch table `_wentry_point`) without
    /// oop verification or safepoint poll.
    pub fn dispatch_via(
        &mut self,
        state: TosState,
        table_addr: u64,
    ) -> Result<(), AssemblerError> {
        self.dispatch_base(state, table_addr, false, false)
    }

    /// Convenience helper: dispatch a specific known bytecode `code` by loading
    /// its opcode byte into `rbx` and jumping through the active table.
    pub fn dispatch_bytecode(
        &mut self,
        state: TosState,
        code: Bytecode,
    ) -> Result<(), AssemblerError> {
        self.masm
            .asm
            .mov_imm_reg(OperandSize::Size4, (code as i32) as u64, regs::RMETHOD)?;
        self.dispatch_only(state, false)
    }

    // -----------------------------------------------------------------------
    // Synchronization (fast-path stack locking + slow-path VM call)
    // -----------------------------------------------------------------------

    /// `lock_object(Register lock_reg)`:
    /// HotSpot x86_64 fast-path monitor enter on the `BasicObjectLock` pointed
    /// to by `lock_reg` (must not be `RAX` or `RCX`).
    ///
    /// Fast path:
    ///   1. `obj_reg (rcx) = [lock_reg + BASIC_OBJECT_LOCK_OBJ]`
    ///   2. `swap_reg (rax) = [obj_reg + OOP_MARK] | MARK_UNLOCKED_VALUE`
    ///   3. `[lock_reg + BASIC_OBJECT_LOCK_LOCK] = swap_reg`
    ///   4. `lock cmpxchg [obj_reg + OOP_MARK], lock_reg`
    ///   5. `je done`
    /// Recursive check:
    ///   6. `sub rax, rsp; and rax, -4096; mov [lock_reg + BASIC_OBJECT_LOCK_LOCK], rax; je done`
    /// Slow path:
    ///   7. `super_call_VM_leaf("InterpreterRuntime::monitorenter", &[r15_thread, lock_reg])`
    ///   8. `done:`
    pub fn lock_object(&mut self, lock_reg: Register) -> Result<(), AssemblerError> {
        let swap_reg = Register::RAX;
        let obj_reg = Register::RCX;
        if lock_reg == swap_reg || lock_reg == obj_reg {
            return Err(AssemblerError::InvalidOperand(
                "lock_object: lock_reg must not be rax or rcx".into(),
            ));
        }

        let done = self.masm.asm.new_label();

        // Load object from BasicObjectLock::_obj
        self.masm.asm.movq(
            obj_reg,
            RmOperand::Mem(Address::base_disp(lock_reg, offsets::BASIC_OBJECT_LOCK_OBJ)),
        )?;
        // Load object's mark word
        self.masm.asm.movq(
            swap_reg,
            RmOperand::Mem(Address::base_disp(obj_reg, offsets::OOP_MARK)),
        )?;
        // Expect unlocked mark word (low bits = 01)
        self.masm.asm.or_imm(
            RmOperand::Reg(swap_reg),
            offsets::MARK_UNLOCKED_VALUE,
            OperandSize::Size8,
        )?;
        // Save displaced header in BasicLock::_displaced_header
        self.masm.asm.movq_store(
            RmOperand::Mem(Address::base_disp(lock_reg, offsets::BASIC_OBJECT_LOCK_LOCK)),
            swap_reg,
        )?;
        // Atomic CAS: if [obj + mark] == rax, write lock_reg into [obj + mark]
        self.masm.asm.emit_byte(0xF0); // LOCK prefix
        self.masm.asm.cmpxchg(
            RmOperand::Mem(Address::base_disp(obj_reg, offsets::OOP_MARK)),
            RmOperand::Reg(lock_reg),
            OperandSize::Size8,
        )?;
        self.masm.asm.jcc_near(ConditionCode::E, done)?;

        // Check for recursive lock owned by current thread's stack
        self.masm.asm.sub(
            RmOperand::Reg(swap_reg),
            RmOperand::Reg(regs::RESP),
            OperandSize::Size8,
        )?;
        self.masm.asm.and_imm(
            RmOperand::Reg(swap_reg),
            -4096,
            OperandSize::Size8,
        )?;
        self.masm.asm.movq_store(
            RmOperand::Mem(Address::base_disp(lock_reg, offsets::BASIC_OBJECT_LOCK_LOCK)),
            swap_reg,
        )?;
        self.masm.asm.jcc_near(ConditionCode::E, done)?;

        // Slow path: call InterpreterRuntime::monitorenter(thread, lock_reg)
        self.super_call_VM_leaf(
            CallTarget::Symbol("InterpreterRuntime::monitorenter".into()),
            &[regs::RTHREAD, lock_reg],
        )?;

        self.masm.asm.bind(done)
    }

    /// `unlock_object(Register lock_reg)`:
    /// HotSpot x86_64 fast-path monitor exit on the `BasicObjectLock` pointed
    /// to by `lock_reg` (must not be `RAX`, `RCX`, or `RDX`).
    ///
    /// Fast path:
    ///   1. `header_reg (rdx) = [lock_reg + BASIC_OBJECT_LOCK_LOCK]`
    ///   2. `obj_reg (rcx) = [lock_reg + BASIC_OBJECT_LOCK_OBJ]`
    ///   3. `[lock_reg + BASIC_OBJECT_LOCK_OBJ] = 0`
    ///   4. `test rdx, rdx; je done` (recursive lock -> nothing to CAS)
    ///   5. `mov rax, lock_reg; lock cmpxchg [obj_reg + OOP_MARK], rdx; je done`
    /// Slow path:
    ///   6. Restore `[lock_reg + BASIC_OBJECT_LOCK_OBJ] = obj_reg`
    ///   7. `super_call_VM_leaf("InterpreterRuntime::monitorexit", &[r15_thread, lock_reg])`
    ///   8. `done:`
    pub fn unlock_object(&mut self, lock_reg: Register) -> Result<(), AssemblerError> {
        let header_reg = Register::RDX;
        let obj_reg = Register::RCX;
        let swap_reg = Register::RAX;
        if lock_reg == swap_reg || lock_reg == obj_reg || lock_reg == header_reg {
            return Err(AssemblerError::InvalidOperand(
                "unlock_object: lock_reg must not be rax, rcx, or rdx".into(),
            ));
        }

        let done = self.masm.asm.new_label();

        // Load displaced header and object
        self.masm.asm.movq(
            header_reg,
            RmOperand::Mem(Address::base_disp(lock_reg, offsets::BASIC_OBJECT_LOCK_LOCK)),
        )?;
        self.masm.asm.movq(
            obj_reg,
            RmOperand::Mem(Address::base_disp(lock_reg, offsets::BASIC_OBJECT_LOCK_OBJ)),
        )?;
        // Free the BasicObjectLock entry optimistically
        self.masm.asm.mov_imm_mem(
            OperandSize::Size8,
            RmOperand::Mem(Address::base_disp(lock_reg, offsets::BASIC_OBJECT_LOCK_OBJ)),
            0,
        )?;
        // Recursive lock has displaced_header == 0
        self.masm.asm.test_op(
            RmOperand::Reg(header_reg),
            RmOperand::Reg(header_reg),
            OperandSize::Size8,
        )?;
        self.masm.asm.jcc_near(ConditionCode::E, done)?;

        // Attempt atomic unlock: if [obj + mark] == lock_reg, restore displaced header
        self.masm
            .asm
            .mov_reg_reg(OperandSize::Size8, swap_reg, lock_reg)?;
        self.masm.asm.emit_byte(0xF0); // LOCK prefix
        self.masm.asm.cmpxchg(
            RmOperand::Mem(Address::base_disp(obj_reg, offsets::OOP_MARK)),
            RmOperand::Reg(header_reg),
            OperandSize::Size8,
        )?;
        self.masm.asm.jcc_near(ConditionCode::E, done)?;

        // Slow path: restore BasicObjectLock::_obj and call InterpreterRuntime::monitorexit
        self.masm.asm.movq_store(
            RmOperand::Mem(Address::base_disp(lock_reg, offsets::BASIC_OBJECT_LOCK_OBJ)),
            obj_reg,
        )?;
        self.super_call_VM_leaf(
            CallTarget::Symbol("InterpreterRuntime::monitorexit".into()),
            &[regs::RTHREAD, lock_reg],
        )?;

        self.masm.asm.bind(done)
    }

    // -----------------------------------------------------------------------
    // Invocation / backedge counters & MethodData profiling
    // -----------------------------------------------------------------------

    /// `increment_invocation_counter(Register inv_counter, Register backedge_counter)`:
    /// Loads `MethodCounters*` from `[rbx + METHOD_COUNTERS]` into `RSCRATCH1`,
    /// increments `_invocation_counter` by `COUNTER_INCREMENT`, stores it back,
    /// and leaves the combined invocation + backedge count in `inv_counter`.
    pub fn increment_invocation_counter(
        &mut self,
        inv_counter: Register,
        backedge_counter: Register,
    ) -> Result<(), AssemblerError> {
        let counters = regs::RSCRATCH1;
        let skip = self.masm.asm.new_label();

        self.masm.asm.movq(
            counters,
            RmOperand::Mem(Address::base_disp(regs::RMETHOD, offsets::METHOD_COUNTERS)),
        )?;
        self.masm.asm.test_op(
            RmOperand::Reg(counters),
            RmOperand::Reg(counters),
            OperandSize::Size8,
        )?;
        self.masm.asm.jcc_near(ConditionCode::E, skip)?;

        // Load both 32-bit counters
        self.masm.asm.movl(
            inv_counter,
            RmOperand::Mem(Address::base_disp(counters, offsets::INVOCATION_COUNTER)),
        )?;
        self.masm.asm.movl(
            backedge_counter,
            RmOperand::Mem(Address::base_disp(counters, offsets::BACKEDGE_COUNTER)),
        )?;
        // Increment invocation counter and store back
        self.masm.asm.add_imm(
            RmOperand::Reg(inv_counter),
            offsets::COUNTER_INCREMENT,
            OperandSize::Size4,
        )?;
        self.masm.asm.movl_store(
            RmOperand::Mem(Address::base_disp(counters, offsets::INVOCATION_COUNTER)),
            inv_counter,
        )?;
        // Combine masked backedge counter + invocation counter in inv_counter
        self.masm.asm.and_imm(
            RmOperand::Reg(backedge_counter),
            offsets::COUNTER_MASK,
            OperandSize::Size4,
        )?;
        self.masm.asm.add(
            RmOperand::Reg(inv_counter),
            RmOperand::Reg(backedge_counter),
            OperandSize::Size4,
        )?;

        self.masm.asm.bind(skip)
    }

    /// `increment_backedge_counter(Register inv_counter, Register backedge_counter)`:
    /// Loads `MethodCounters*` from `[rbx + METHOD_COUNTERS]` into `RSCRATCH1`,
    /// increments `_backedge_counter` by `COUNTER_INCREMENT`, stores it back,
    /// and leaves the combined invocation + backedge count in `inv_counter`.
    pub fn increment_backedge_counter(
        &mut self,
        inv_counter: Register,
        backedge_counter: Register,
    ) -> Result<(), AssemblerError> {
        let counters = regs::RSCRATCH1;
        let skip = self.masm.asm.new_label();

        self.masm.asm.movq(
            counters,
            RmOperand::Mem(Address::base_disp(regs::RMETHOD, offsets::METHOD_COUNTERS)),
        )?;
        self.masm.asm.test_op(
            RmOperand::Reg(counters),
            RmOperand::Reg(counters),
            OperandSize::Size8,
        )?;
        self.masm.asm.jcc_near(ConditionCode::E, skip)?;

        self.masm.asm.movl(
            inv_counter,
            RmOperand::Mem(Address::base_disp(counters, offsets::INVOCATION_COUNTER)),
        )?;
        self.masm.asm.movl(
            backedge_counter,
            RmOperand::Mem(Address::base_disp(counters, offsets::BACKEDGE_COUNTER)),
        )?;
        // Increment backedge counter and store back
        self.masm.asm.add_imm(
            RmOperand::Reg(backedge_counter),
            offsets::COUNTER_INCREMENT,
            OperandSize::Size4,
        )?;
        self.masm.asm.movl_store(
            RmOperand::Mem(Address::base_disp(counters, offsets::BACKEDGE_COUNTER)),
            backedge_counter,
        )?;
        // Combine masked invocation counter + backedge counter in inv_counter
        self.masm.asm.and_imm(
            RmOperand::Reg(inv_counter),
            offsets::COUNTER_MASK,
            OperandSize::Size4,
        )?;
        self.masm.asm.add(
            RmOperand::Reg(inv_counter),
            RmOperand::Reg(backedge_counter),
            OperandSize::Size4,
        )?;

        self.masm.asm.bind(skip)
    }

    /// `profile_branch(Register mdp, bool taken)`:
    /// Updates `BranchData` at `[rbp + MDP]`:
    ///   - Loads `mdp` from `[rbp + MDP]`; skips if null
    ///   - Increments `taken` or `not_taken` 64-bit counter
    ///   - If `taken`, advances `mdp` by `[mdp + BRANCH_DATA_DISPLACEMENT]`
    ///     and stores the updated `mdp` back to `[rbp + MDP]`.
    pub fn profile_branch(
        &mut self,
        mdp: Register,
        taken: bool,
    ) -> Result<(), AssemblerError> {
        let skip = self.masm.asm.new_label();

        self.masm.asm.movq(
            mdp,
            RmOperand::Mem(Address::base_disp(regs::RFP, frame_offsets::MDP)),
        )?;
        self.masm.asm.test_op(
            RmOperand::Reg(mdp),
            RmOperand::Reg(mdp),
            OperandSize::Size8,
        )?;
        self.masm.asm.jcc_near(ConditionCode::E, skip)?;

        let counter_off = if taken {
            offsets::BRANCH_DATA_TAKEN
        } else {
            offsets::BRANCH_DATA_NOT_TAKEN
        };
        self.masm.asm.add_imm(
            RmOperand::Mem(Address::base_disp(mdp, counter_off)),
            1,
            OperandSize::Size8,
        )?;

        if taken {
            self.masm.asm.add(
                RmOperand::Reg(mdp),
                RmOperand::Mem(Address::base_disp(mdp, offsets::BRANCH_DATA_DISPLACEMENT)),
                OperandSize::Size8,
            )?;
            self.masm.asm.movq_store(
                RmOperand::Mem(Address::base_disp(regs::RFP, frame_offsets::MDP)),
                mdp,
            )?;
        }

        self.masm.asm.bind(skip)
    }

    /// `profile_null_seen(Register mdp)`:
    /// Sets `BitData::null_seen` flag in `DataLayout::_flags` when `[rbp + MDP]`
    /// is non-null.
    pub fn profile_null_seen(&mut self, mdp: Register) -> Result<(), AssemblerError> {
        let skip = self.masm.asm.new_label();

        self.masm.asm.movq(
            mdp,
            RmOperand::Mem(Address::base_disp(regs::RFP, frame_offsets::MDP)),
        )?;
        self.masm.asm.test_op(
            RmOperand::Reg(mdp),
            RmOperand::Reg(mdp),
            OperandSize::Size8,
        )?;
        self.masm.asm.jcc_near(ConditionCode::E, skip)?;

        self.masm.asm.or_imm(
            RmOperand::Mem(Address::base_disp(mdp, offsets::DATA_LAYOUT_FLAGS)),
            offsets::NULL_SEEN_FLAG,
            OperandSize::Size1,
        )?;

        self.masm.asm.bind(skip)
    }

    /// `profile_typecheck(Register mdp, Register klass, Register reg2)`:
    /// Records an observed `klass` into `ReceiverTypeData` at `[rbp + MDP]`
    /// (incrementing an existing matching row or populating an empty row) and
    /// advances `mdp` past the `ReceiverTypeData` entry.
    pub fn profile_typecheck(
        &mut self,
        mdp: Register,
        klass: Register,
        reg2: Register,
    ) -> Result<(), AssemblerError> {
        let skip = self.masm.asm.new_label();
        let done_update = self.masm.asm.new_label();

        self.masm.asm.movq(
            mdp,
            RmOperand::Mem(Address::base_disp(regs::RFP, frame_offsets::MDP)),
        )?;
        self.masm.asm.test_op(
            RmOperand::Reg(mdp),
            RmOperand::Reg(mdp),
            OperandSize::Size8,
        )?;
        self.masm.asm.jcc_near(ConditionCode::E, skip)?;

        for row in 0..offsets::RECEIVER_TYPE_ROW_LIMIT {
            let next_row = self.masm.asm.new_label();
            let row_klass_off =
                offsets::RECEIVER_TYPE_ROW0_KLASS + (row as i64) * offsets::RECEIVER_TYPE_ROW_STRIDE;
            let row_count_off =
                offsets::RECEIVER_TYPE_ROW0_COUNT + (row as i64) * offsets::RECEIVER_TYPE_ROW_STRIDE;

            // Load recorded klass for this row
            self.masm.asm.movq(
                reg2,
                RmOperand::Mem(Address::base_disp(mdp, row_klass_off)),
            )?;
            // Match?
            self.masm.asm.cmp_op(
                RmOperand::Reg(reg2),
                RmOperand::Reg(klass),
                OperandSize::Size8,
            )?;
            let found = self.masm.asm.new_label();
            self.masm.asm.jcc_near(ConditionCode::E, found)?;

            // Empty slot?
            self.masm.asm.test_op(
                RmOperand::Reg(reg2),
                RmOperand::Reg(reg2),
                OperandSize::Size8,
            )?;
            self.masm.asm.jcc_near(ConditionCode::NE, next_row)?;

            // Claim empty slot with klass
            self.masm.asm.movq_store(
                RmOperand::Mem(Address::base_disp(mdp, row_klass_off)),
                klass,
            )?;

            self.masm.asm.bind(found)?;
            self.masm.asm.add_imm(
                RmOperand::Mem(Address::base_disp(mdp, row_count_off)),
                1,
                OperandSize::Size8,
            )?;
            self.masm.asm.jmp_near(done_update)?;

            self.masm.asm.bind(next_row)?;
        }

        self.masm.asm.bind(done_update)?;
        // Advance mdp past ReceiverTypeData
        self.masm.asm.add_imm(
            RmOperand::Reg(mdp),
            offsets::RECEIVER_TYPE_DATA_SIZE,
            OperandSize::Size8,
        )?;
        self.masm.asm.movq_store(
            RmOperand::Mem(Address::base_disp(regs::RFP, frame_offsets::MDP)),
            mdp,
        )?;

        self.masm.asm.bind(skip)
    }

    // -----------------------------------------------------------------------
    // Verification & JVMTI method entry/exit notifications
    // -----------------------------------------------------------------------

    /// `verify_oop(Register reg, TosState state)`:
    /// When `self.verify_oops` is enabled and `state == TosState::Atos`, calls
    /// `StubRoutines::verify_oop` preserving `reg` and `RTOS`.
    pub fn verify_oop(
        &mut self,
        reg: Register,
        state: TosState,
    ) -> Result<(), AssemblerError> {
        if !self.verify_oops || state != TosState::Atos {
            return Ok(());
        }
        self.masm.asm.push(regs::RTOS)?;
        self.super_call_VM_leaf(
            CallTarget::Symbol("StubRoutines::verify_oop".into()),
            &[reg],
        )?;
        self.masm.asm.pop(regs::RTOS)
    }

    /// `verify_FPU(int stack_depth, TosState state)`:
    /// On x86_64 (SSE2 scalar registers, no x87 FPU stack), this is a no-op,
    /// matching HotSpot `interp_masm_x86.cpp` under `_LP64`.
    pub fn verify_FPU(
        &mut self,
        _stack_depth: i32,
        _state: TosState,
    ) -> Result<(), AssemblerError> {
        Ok(())
    }

    /// `notify_method_entry()`:
    /// Checks `JvmtiExport::_notify_method_entry` flag; if non-zero, calls
    /// `InterpreterRuntime::post_method_entry(r15_thread)`.
    pub fn notify_method_entry(&mut self) -> Result<(), AssemblerError> {
        let skip = self.masm.asm.new_label();
        self.masm.asm.mov_imm64_external(
            regs::RSCRATCH1,
            "JvmtiExport::_notify_method_entry",
            0,
        )?;
        self.masm.asm.cmp_imm(
            RmOperand::Mem(Address::ind(regs::RSCRATCH1)),
            0,
            OperandSize::Size1,
        )?;
        self.masm.asm.jcc_near(ConditionCode::E, skip)?;

        self.super_call_VM_leaf(
            CallTarget::Symbol("InterpreterRuntime::post_method_entry".into()),
            &[regs::RTHREAD],
        )?;

        self.masm.asm.bind(skip)
    }

    /// `notify_method_exit(TosState state, bool notify_jvmti)`:
    /// If `notify_jvmti` is true, checks `JvmtiExport::_notify_method_exit`;
    /// when non-zero, preserves the return value for `state` on the expression
    /// stack, calls `InterpreterRuntime::post_method_exit(r15_thread)`, and
    /// restores the return value.
    pub fn notify_method_exit(
        &mut self,
        state: TosState,
        notify_jvmti: bool,
    ) -> Result<(), AssemblerError> {
        if !notify_jvmti {
            return Ok(());
        }
        let skip = self.masm.asm.new_label();
        self.masm.asm.mov_imm64_external(
            regs::RSCRATCH1,
            "JvmtiExport::_notify_method_exit",
            0,
        )?;
        self.masm.asm.cmp_imm(
            RmOperand::Mem(Address::ind(regs::RSCRATCH1)),
            0,
            OperandSize::Size1,
        )?;
        self.masm.asm.jcc_near(ConditionCode::E, skip)?;

        self.push(state)?;
        self.super_call_VM_leaf(
            CallTarget::Symbol("InterpreterRuntime::post_method_exit".into()),
            &[regs::RTHREAD],
        )?;
        self.pop(state)?;

        self.masm.asm.bind(skip)
    }
}

// ---------------------------------------------------------------------------
// Unit tests verifying emitted x86_64 machine code sequences
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn push_and_pop_int_and_ptr_emit_expected_x86_64() {
        let mut im = InterpreterMacroAssembler::with_capacity(64);
        im.push_i(Register::RAX).unwrap();
        im.push_ptr(Register::R12).unwrap();
        im.pop_ptr(Register::R12).unwrap();
        im.pop_i(Register::RAX).unwrap();

        let bytes = im.code_bytes();
        // push rax => 0x50
        assert_eq!(bytes[0], 0x50);
        // push r12 => 0x41 0x54
        assert_eq!(&bytes[1..3], &[0x41, 0x54]);
        // pop r12 => 0x41 0x5C
        assert_eq!(&bytes[3..5], &[0x41, 0x5C]);
        // pop_i rax => mov eax, [rsp] (8B 04 24) ; add rsp, 8 (48 83 C4 08)
        assert_eq!(&bytes[5..8], &[0x8B, 0x04, 0x24]);
        assert_eq!(&bytes[8..12], &[0x48, 0x83, 0xC4, 0x08]);
    }

    #[test]
    fn push_and_pop_long_float_double_emit_expected_x86_64() {
        let mut im = InterpreterMacroAssembler::with_capacity(128);
        im.push_l(Register::RAX).unwrap();
        im.pop_l(Register::RAX).unwrap();
        im.push_f(FloatRegister::XMM0).unwrap();
        im.pop_f(FloatRegister::XMM0).unwrap();
        im.push_d(FloatRegister::XMM0).unwrap();
        im.pop_d(FloatRegister::XMM0).unwrap();

        let bytes = im.code_bytes();
        // push_l starts with: sub rsp, 16 => 48 83 EC 10
        assert_eq!(&bytes[0..4], &[0x48, 0x83, 0xEC, 0x10]);
        // mov [rsp], rax => 48 89 04 24
        assert_eq!(&bytes[4..8], &[0x48, 0x89, 0x04, 0x24]);
        // Contains SSE scalar single (F3 0F 11 / F3 0F 10) and double (F2 0F 11 / F2 0F 10)
        assert!(bytes.windows(3).any(|w| w == [0xF3, 0x0F, 0x11]));
        assert!(bytes.windows(3).any(|w| w == [0xF3, 0x0F, 0x10]));
        assert!(bytes.windows(3).any(|w| w == [0xF2, 0x0F, 0x11]));
        assert!(bytes.windows(3).any(|w| w == [0xF2, 0x0F, 0x10]));
    }

    #[test]
    fn frame_and_constant_pool_accessors_emit_rbp_relative_loads() {
        let mut im = InterpreterMacroAssembler::with_capacity(128);
        im.get_method(Register::RBX).unwrap();
        im.get_constant_pool_cache(Register::RDX).unwrap();
        im.get_cpool_and_tags(Register::RCX, Register::RSI).unwrap();

        let bytes = im.code_bytes();
        // get_method(rbx): mov rbx, [rbp - 24] => 48 8B 5D E8
        assert_eq!(&bytes[0..4], &[0x48, 0x8B, 0x5D, (-24i8) as u8]);
        // get_constant_pool_cache(rdx): mov rdx, [rbp - 48] => 48 8B 55 D0
        assert_eq!(&bytes[4..8], &[0x48, 0x8B, 0x55, (-48i8) as u8]);
        // get_cpool_and_tags emitted 4 loads (method, const, constants, tags)
        assert!(bytes.len() >= 24);
    }

    #[test]
    fn local_load_store_and_bcp_index_helpers() {
        let mut im = InterpreterMacroAssembler::with_capacity(128);
        im.load_local_int(Register::RAX, Register::RCX).unwrap();
        im.load_local_long(Register::RAX, Register::RCX).unwrap();
        im.load_local_ptr(Register::RDX, Register::RCX).unwrap();
        im.store_local_int(Register::RCX, Register::RAX).unwrap();
        im.store_local_long(Register::RCX, Register::RAX).unwrap();
        im.store_local_ptr(Register::RCX, Register::RDX).unwrap();
        im.get_unsigned_2_byte_index_at_bcp(Register::RAX, 1).unwrap();
        im.get_index_at_bcp(Register::RDX, 1, 1).unwrap();
        im.get_index_at_bcp(Register::RDX, 1, 2).unwrap();
        im.get_index_at_bcp(Register::RDX, 1, 4).unwrap();
        assert!(im.get_index_at_bcp(Register::RDX, 1, 3).is_err());

        let bytes = im.code_bytes();
        // get_unsigned_2_byte_index_at_bcp emits movzx eax, word [r13+1] (41 0F B7 45 01) + rol ax, 8 (66 C1 C0 08)
        assert!(bytes.windows(5).any(|w| w == [0x41, 0x0F, 0xB7, 0x45, 0x01]));
        assert!(bytes.windows(4).any(|w| w == [0x66, 0xC1, 0xC0, 0x08]));
    }

    #[test]
    fn dispatch_next_and_dispatch_via_emit_indirect_table_jump() {
        let mut im = InterpreterMacroAssembler::with_capacity(128);
        im.set_dispatch_tables(DispatchTables {
            active_table: 0x0000_7FF0_1000_0000,
            normal_table: 0x0000_7FF0_2000_0000,
        });
        im.dispatch_prolog(TosState::Itos, 1).unwrap();
        im.dispatch_next(TosState::Itos, 1, false).unwrap();
        im.dispatch_only_normal(TosState::Vtos).unwrap();
        im.dispatch_via(TosState::Vtos, 0x0000_7FF0_3000_0000).unwrap();

        let bytes = im.code_bytes();
        // movzx ebx, byte [r13 + 1] => 41 0F B6 5D 01
        assert_eq!(&bytes[0..5], &[0x41, 0x0F, 0xB6, 0x5D, 0x01]);
        // add r13, 1 => 49 83 C5 01
        assert_eq!(&bytes[5..9], &[0x49, 0x83, 0xC5, 0x01]);
        // Indirect jump: jmp [r10 + rbx*8] => 41 FF 24 DA
        assert!(bytes.windows(4).any(|w| w == [0x41, 0xFF, 0x24, 0xDA]));
    }

    #[test]
    fn lock_and_unlock_object_emit_lock_cmpxchg_and_slow_path() {
        let mut im = InterpreterMacroAssembler::with_capacity(256);
        im.lock_object(Register::RDI).unwrap();
        im.unlock_object(Register::RDI).unwrap();

        let bytes = im.code_bytes();
        // LOCK prefix (0xF0) followed by REX.W (0x48) + 0F B1 (cmpxchg)
        let lock_cas_count = bytes
            .windows(4)
            .filter(|w| w[0] == 0xF0 && w[1] == 0x48 && w[2] == 0x0F && w[3] == 0xB1)
            .count();
        assert_eq!(lock_cas_count, 2, "expected lock cmpxchg in both lock_object and unlock_object");
        // Verify slow-path runtime call relocations were recorded
        let relocs = &im.masm.asm.code.insts.relocs;
        assert!(relocs.len() >= 2);
    }

    #[test]
    fn counters_profiling_verify_and_jvmti_emit_valid_sequences() {
        let mut im = InterpreterMacroAssembler::with_capacity(512);
        im.set_verify_oops(true);
        im.increment_invocation_counter(Register::RAX, Register::RDX).unwrap();
        im.increment_backedge_counter(Register::RAX, Register::RDX).unwrap();
        im.profile_branch(Register::RSI, true).unwrap();
        im.profile_branch(Register::RSI, false).unwrap();
        im.profile_null_seen(Register::RSI).unwrap();
        im.profile_typecheck(Register::RSI, Register::RDX, Register::RCX).unwrap();
        im.verify_oop(Register::RAX, TosState::Atos).unwrap();
        im.verify_FPU(0, TosState::Dtos).unwrap();
        im.notify_method_entry().unwrap();
        im.notify_method_exit(TosState::Itos, true).unwrap();
        im.pop_and_check_object(
            Register::RAX,
            Some(CallTarget::Symbol("InterpreterRuntime::throw_NullPointerException".into())),
        )
        .unwrap();

        assert!(im.code_bytes().len() > 150);
    }
}
