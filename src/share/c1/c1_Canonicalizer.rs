/*
 * Port of OpenJDK 25 HotSpot c1_Canonicalizer
 * (share/c1/c1_Canonicalizer.hpp / c1_Canonicalizer.cpp)
 *
 * Algebraic simplification & constant folding on C1 HIR operations.
 */

/// Binary arithmetic/logic operator for C1 canonicalization.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CanonOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    And,
    Or,
    Xor,
    Shl,
    Shr,
    Ushr,
}

/// Operand abstraction for C1 canonicalization.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CanonVal {
    ConstInt(i32),
    Var(usize),
}

/// Port of HotSpot C1 `Canonicalizer`.
pub struct Canonicalizer;

impl Canonicalizer {
    /// Fold constants and algebraic identities (`x + 0 -> x`, `x * 1 -> x`, `x * 0 -> 0`, `x ^ x -> 0`, `x - x -> 0`).
    pub fn canonicalize_int_op(op: CanonOp, x: CanonVal, y: CanonVal) -> Option<CanonVal> {
        match (x, y) {
            (CanonVal::ConstInt(a), CanonVal::ConstInt(b)) => {
                let res = match op {
                    CanonOp::Add => a.wrapping_add(b),
                    CanonOp::Sub => a.wrapping_sub(b),
                    CanonOp::Mul => a.wrapping_mul(b),
                    CanonOp::Div => {
                        if b == 0 {
                            return None;
                        }
                        a.wrapping_div(b)
                    }
                    CanonOp::Rem => {
                        if b == 0 {
                            return None;
                        }
                        a.wrapping_rem(b)
                    }
                    CanonOp::And => a & b,
                    CanonOp::Or => a | b,
                    CanonOp::Xor => a ^ b,
                    CanonOp::Shl => a.wrapping_shl(b as u32),
                    CanonOp::Shr => a.wrapping_shr(b as u32),
                    CanonOp::Ushr => ((a as u32).wrapping_shr(b as u32)) as i32,
                };
                Some(CanonVal::ConstInt(res))
            }
            (v, CanonVal::ConstInt(0)) => match op {
                CanonOp::Add | CanonOp::Sub | CanonOp::Or | CanonOp::Xor | CanonOp::Shl | CanonOp::Shr | CanonOp::Ushr => {
                    Some(v)
                }
                CanonOp::Mul | CanonOp::And => Some(CanonVal::ConstInt(0)),
                _ => None,
            },
            (v, CanonVal::ConstInt(1)) => match op {
                CanonOp::Mul | CanonOp::Div => Some(v),
                CanonOp::Rem => Some(CanonVal::ConstInt(0)),
                _ => None,
            },
            (CanonVal::Var(a), CanonVal::Var(b)) if a == b => match op {
                CanonOp::Sub | CanonOp::Xor => Some(CanonVal::ConstInt(0)),
                CanonOp::And | CanonOp::Or => Some(CanonVal::Var(a)),
                _ => None,
            },
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonicalizer_folds_constants_and_identities() {
        assert_eq!(
            Canonicalizer::canonicalize_int_op(CanonOp::Add, CanonVal::ConstInt(10), CanonVal::ConstInt(32)),
            Some(CanonVal::ConstInt(42))
        );
        assert_eq!(
            Canonicalizer::canonicalize_int_op(CanonOp::Mul, CanonVal::Var(3), CanonVal::ConstInt(0)),
            Some(CanonVal::ConstInt(0))
        );
        assert_eq!(
            Canonicalizer::canonicalize_int_op(CanonOp::Xor, CanonVal::Var(7), CanonVal::Var(7)),
            Some(CanonVal::ConstInt(0))
        );
    }
}
