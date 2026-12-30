/*
 * Port of OpenJDK 25 HotSpot SmallRegisterMap (share/runtime/smallRegisterMap.hpp)
 *
 * Lightweight, zero-overhead register map specialization used by Project Loom
 * continuation freeze/thaw and StackChunk GC scanning when callee-saved
 * register locations do not need to be tracked.
 */

use super::registerMap::{RegisterMap, VMReg};

/// Compact register map specialized on whether outgoing argument oops are included.
///
/// Mirrors HotSpot's `SmallRegisterMapType<bool IncludeArgs>` (`SmallRegisterMapNoArgs`
/// and `SmallRegisterMapWithArgs`).
#[derive(Debug, Clone, Copy, Default)]
pub struct SmallRegisterMap<const INCLUDE_ARGS: bool> {
    in_cont: bool,
}

/// `SmallRegisterMapNoArgs` — never includes argument oops.
pub type SmallRegisterMapNoArgs = SmallRegisterMap<false>;

/// `SmallRegisterMapWithArgs` — includes argument oops.
pub type SmallRegisterMapWithArgs = SmallRegisterMap<true>;

impl<const INCLUDE_ARGS: bool> SmallRegisterMap<INCLUDE_ARGS> {
    pub const fn new() -> Self {
        Self { in_cont: true }
    }

    pub const fn with_in_cont(in_cont: bool) -> Self {
        Self { in_cont }
    }

    #[inline]
    pub const fn include_argument_oops(&self) -> bool {
        INCLUDE_ARGS
    }

    #[inline]
    pub const fn update_map(&self) -> bool {
        false
    }

    #[inline]
    pub const fn walk_cont(&self) -> bool {
        false
    }

    #[inline]
    pub const fn in_cont(&self) -> bool {
        self.in_cont
    }

    #[inline]
    pub const fn location(&self, _reg: VMReg) -> Option<usize> {
        None
    }

    #[inline]
    pub fn set_location(&mut self, _reg: VMReg, _loc: usize) {}

    #[inline]
    pub fn clear(&mut self) {}

    /// Copies the `in_cont` and `include_argument_oops` flags from a full `RegisterMap`.
    pub fn copy_from_register_map(&mut self, map: &RegisterMap) {
        self.in_cont = map.in_cont();
    }
}

/// Global singleton instances matching HotSpot's `SmallRegisterMap::instance_no_args()`
/// and `SmallRegisterMap::instance_with_args()`.
pub const INSTANCE_NO_ARGS: SmallRegisterMapNoArgs = SmallRegisterMapNoArgs::new();
pub const INSTANCE_WITH_ARGS: SmallRegisterMapWithArgs = SmallRegisterMapWithArgs::new();
