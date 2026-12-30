/*
 * Port of OpenJDK 25 HotSpot Relocator (share/runtime/relocator.hpp / relocator.cpp)
 *
 * Bytecode relocator used when inserting or expanding JVM bytecode instructions
 * (e.g. during class retransformation or JSR/branch widening): shifts bytecode
 * offsets, widens 16-bit branches (`goto` -> `goto_w`, `jsr` -> `jsr_w`), and
 * remaps exception handler tables and line-number tables.
 */

/// Listener notified whenever bytecode offsets shift during relocation (`RelocatorListener`).
pub trait RelocatorListener {
    fn relocated(&mut self, bci: usize, delta: isize, new_code_length: usize);
}

/// One exception table entry remapped by `Relocator`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RelocExceptionEntry {
    pub start_pc: u16,
    pub end_pc: u16,
    pub handler_pc: u16,
    pub catch_type: u16,
}

/// One line-number table entry remapped by `Relocator`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RelocLineNumberEntry {
    pub start_pc: u16,
    pub line_number: u16,
}

/// HotSpot `Relocator` — expands a bytecode buffer at `bci` by `delta` bytes
/// and updates branch offsets and auxiliary tables.
#[derive(Debug, Clone)]
pub struct Relocator {
    code: Vec<u8>,
    exception_table: Vec<RelocExceptionEntry>,
    line_number_table: Vec<RelocLineNumberEntry>,
}

impl Relocator {
    pub const OP_GOTO: u8 = 0xA7;
    pub const OP_JSR: u8 = 0xA8;
    pub const OP_GOTO_W: u8 = 0xC8;
    pub const OP_JSR_W: u8 = 0xC9;

    pub fn new(
        code: Vec<u8>,
        exception_table: Vec<RelocExceptionEntry>,
        line_number_table: Vec<RelocLineNumberEntry>,
    ) -> Self {
        Self {
            code,
            exception_table,
            line_number_table,
        }
    }

    #[inline]
    pub fn code(&self) -> &[u8] {
        &self.code
    }

    #[inline]
    pub fn exception_table(&self) -> &[RelocExceptionEntry] {
        &self.exception_table
    }

    #[inline]
    pub fn line_number_table(&self) -> &[RelocLineNumberEntry] {
        &self.line_number_table
    }

    /// Inserts `delta` zero-initialized bytes at `bci`, adjusting exception and
    /// line-number tables and notifying `listener`.
    pub fn insert_space_at(
        &mut self,
        bci: usize,
        delta: usize,
        listener: Option<&mut dyn RelocatorListener>,
    ) -> Result<(), &'static str> {
        if bci > self.code.len() {
            return Err("Relocator::insert_space_at: bci out of range");
        }
        if self.code.len() + delta > u16::MAX as usize {
            return Err("Relocator::insert_space_at: code length exceeds 65535");
        }
        if delta == 0 {
            return Ok(());
        }

        let tail = self.code.split_off(bci);
        self.code.resize(bci + delta, 0);
        self.code.extend_from_slice(&tail);

        self.adjust_exception_table(bci, delta as isize);
        self.adjust_line_number_table(bci, delta as isize);

        if let Some(l) = listener {
            l.relocated(bci, delta as isize, self.code.len());
        }
        Ok(())
    }

    /// Adjusts a signed branch offset from `src_bci` to `target_bci` when `delta`
    /// bytes are inserted at `insert_bci`.
    pub fn compute_relocated_offset(
        src_bci: usize,
        old_offset: i32,
        insert_bci: usize,
        delta: isize,
    ) -> i32 {
        let old_target = (src_bci as isize) + (old_offset as isize);
        let new_src = if src_bci >= insert_bci {
            (src_bci as isize) + delta
        } else {
            src_bci as isize
        };
        let new_target = if old_target >= insert_bci as isize {
            old_target + delta
        } else {
            old_target
        };
        (new_target - new_src) as i32
    }

    /// Widens a 3-byte `goto` or `jsr` at `bci` into a 5-byte `goto_w` or `jsr_w`.
    pub fn widen_branch_at(&mut self, bci: usize, target_offset: i32) -> Result<(), &'static str> {
        if bci + 3 > self.code.len() {
            return Err("Relocator::widen_branch_at: bci out of range");
        }
        let wide_op = match self.code[bci] {
            Self::OP_GOTO => Self::OP_GOTO_W,
            Self::OP_JSR => Self::OP_JSR_W,
            _ => return Err("Relocator::widen_branch_at: opcode is not goto/jsr"),
        };
        self.insert_space_at(bci + 3, 2, None)?;
        self.code[bci] = wide_op;
        self.code[bci + 1..bci + 5].copy_from_slice(&target_offset.to_be_bytes());
        Ok(())
    }

    fn adjust_exception_table(&mut self, bci: usize, delta: isize) {
        let bci_u16 = bci as u16;
        for entry in &mut self.exception_table {
            if entry.start_pc >= bci_u16 {
                entry.start_pc = (entry.start_pc as isize + delta) as u16;
            }
            if entry.end_pc > bci_u16 {
                entry.end_pc = (entry.end_pc as isize + delta) as u16;
            }
            if entry.handler_pc >= bci_u16 {
                entry.handler_pc = (entry.handler_pc as isize + delta) as u16;
            }
        }
    }

    fn adjust_line_number_table(&mut self, bci: usize, delta: isize) {
        let bci_u16 = bci as u16;
        for entry in &mut self.line_number_table {
            if entry.start_pc >= bci_u16 {
                entry.start_pc = (entry.start_pc as isize + delta) as u16;
            }
        }
    }
}
