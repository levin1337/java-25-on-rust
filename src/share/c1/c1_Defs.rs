/*
 * Port of OpenJDK 25 HotSpot c1_Defs
 * (share/c1/c1_Defs.hpp)
 */

pub const PD_NOF_CPU_REGS_FRAME_MAP: usize = 16;
pub const PD_NOF_FPU_REGS_FRAME_MAP: usize = 16;
pub const PD_NOF_CALLER_SAVE_CPU_REGS_FRAME_MAP: usize = 13;
pub const PD_NOF_CPU_REGS_REG_ALLOC: usize = 14;
pub const PD_NOF_FPU_REGS_REG_ALLOC: usize = 16;
pub const PD_NOF_CPU_REGS_LINEARSCAN: usize = 16;
pub const PD_NOF_FPU_REGS_LINEARSCAN: usize = 16;
pub const PD_FIRST_CPU_REG: usize = 0;
pub const PD_LAST_CPU_REG: usize = 15;
pub const PD_FIRST_FPU_REG: usize = 16;
pub const PD_LAST_FPU_REG: usize = 31;
pub const PD_TWO_OPERAND_LIR_FORM: bool = true;
