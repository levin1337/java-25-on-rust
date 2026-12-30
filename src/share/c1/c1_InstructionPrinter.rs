/*
 * Port of OpenJDK 25 HotSpot c1_InstructionPrinter
 * (share/c1/c1_InstructionPrinter.hpp / c1_InstructionPrinter.cpp)
 */

use super::c1_ValueType::ValueType;

/// Pretty-printer for C1 HIR instructions (`InstructionPrinter`).
pub struct InstructionPrinter;

impl InstructionPrinter {
    pub fn basic_type_name(ty: ValueType) -> &'static str {
        match ty {
            ValueType::Void => "void",
            ValueType::Int | ValueType::IntConstant(_) => "int",
            ValueType::Long | ValueType::LongConstant(_) => "long",
            ValueType::Float | ValueType::FloatConstant(_) => "float",
            ValueType::Double | ValueType::DoubleConstant(_) => "double",
            ValueType::Object | ValueType::ObjectNull | ValueType::ObjectConstant(_) => "object",
            ValueType::Address(_) => "address",
            ValueType::Metadata(_) => "metadata",
            ValueType::Illegal => "illegal",
        }
    }

    pub fn format_instr(bci: i32, id: usize, op_name: &str, ty: ValueType) -> String {
        format!("{bci:4}  {id:<4}  {} {op_name}", Self::basic_type_name(ty))
    }
}
