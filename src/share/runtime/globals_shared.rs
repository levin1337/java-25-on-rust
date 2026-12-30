/*
 * Port of OpenJDK 25 HotSpot globals_shared.hpp (share/runtime/globals_shared.hpp)
 *
 * Shared flag declaration helpers and flag kind attribute constants.
 */

use super::flags::jvmFlag::{JVMFlag, JVMFlagValue};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlagKind {
    Product,
    Manageable,
    Diagnostic,
    Experimental,
    Develop,
    Lp64Product,
}

impl FlagKind {
    pub const fn to_mask(self) -> u32 {
        match self {
            Self::Product => JVMFlag::KIND_PRODUCT,
            Self::Manageable => JVMFlag::KIND_PRODUCT | JVMFlag::KIND_MANAGEABLE,
            Self::Diagnostic => JVMFlag::KIND_DIAGNOSTIC,
            Self::Experimental => JVMFlag::KIND_EXPERIMENTAL,
            Self::Develop => JVMFlag::KIND_DEVELOP,
            Self::Lp64Product => JVMFlag::KIND_LP64_PRODUCT | JVMFlag::KIND_PRODUCT,
        }
    }
}

/// Builds a `JVMFlag` definition from shared descriptor fields.
pub fn define_flag(
    name: &'static str,
    default_value: JVMFlagValue,
    kind: FlagKind,
    doc: &'static str,
) -> JVMFlag {
    JVMFlag::new(name, default_value, kind.to_mask(), doc)
}
