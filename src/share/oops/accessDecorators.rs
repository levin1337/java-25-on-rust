/*
 * Port of OpenJDK 25 HotSpot Access Decorators (share/oops/accessDecorators.hpp)
 *
 * Bitflag decorators controlling memory ordering, barrier strength, reference
 * strength, access location, arraycopy properties, and resolve barriers.
 */

/// 64-bit decorator bitset (`typedef uint64_t DecoratorSet`).
pub type DecoratorSet = u64;

// == General Decorators ==
pub const DECORATORS_NONE: DecoratorSet = 0;

// == Internal Decorators ==
pub const INTERNAL_CONVERT_COMPRESSED_OOP: DecoratorSet = 1 << 1;
pub const INTERNAL_VALUE_IS_OOP: DecoratorSet = 1 << 2;
pub const INTERNAL_RT_USE_COMPRESSED_OOPS: DecoratorSet = 1 << 5;
pub const INTERNAL_DECORATOR_MASK: DecoratorSet =
    INTERNAL_CONVERT_COMPRESSED_OOP | INTERNAL_VALUE_IS_OOP | INTERNAL_RT_USE_COMPRESSED_OOPS;

// == Memory Ordering Decorators ==
pub const MO_UNORDERED: DecoratorSet = 1 << 6;
pub const MO_RELAXED: DecoratorSet = 1 << 7;
/// Alias for C++ volatile / word-atomic accesses (HotSpot maps volatile to MO_RELAXED).
pub const MO_VOLATILE: DecoratorSet = MO_RELAXED;
pub const MO_ACQUIRE: DecoratorSet = 1 << 8;
pub const MO_RELEASE: DecoratorSet = 1 << 9;
pub const MO_SEQ_CST: DecoratorSet = 1 << 10;
pub const MO_DECORATOR_MASK: DecoratorSet =
    MO_UNORDERED | MO_RELAXED | MO_ACQUIRE | MO_RELEASE | MO_SEQ_CST;

// == Barrier Strength Decorators ==
pub const AS_RAW: DecoratorSet = 1 << 11;
pub const AS_NO_KEEPALIVE: DecoratorSet = 1 << 12;
pub const AS_NORMAL: DecoratorSet = 1 << 13;
pub const AS_DECORATOR_MASK: DecoratorSet = AS_RAW | AS_NO_KEEPALIVE | AS_NORMAL;

// == Reference Strength Decorators ==
pub const ON_STRONG_OOP_REF: DecoratorSet = 1 << 14;
pub const ON_WEAK_OOP_REF: DecoratorSet = 1 << 15;
pub const ON_PHANTOM_OOP_REF: DecoratorSet = 1 << 16;
pub const ON_UNKNOWN_OOP_REF: DecoratorSet = 1 << 17;
pub const ON_DECORATOR_MASK: DecoratorSet =
    ON_STRONG_OOP_REF | ON_WEAK_OOP_REF | ON_PHANTOM_OOP_REF | ON_UNKNOWN_OOP_REF;

// == Access Location Decorators ==
pub const IN_HEAP: DecoratorSet = 1 << 18;
pub const IN_NATIVE: DecoratorSet = 1 << 19;
pub const IN_DECORATOR_MASK: DecoratorSet = IN_HEAP | IN_NATIVE;

// == Boolean Flag Decorators ==
pub const IS_ARRAY: DecoratorSet = 1 << 20;
pub const IS_DEST_UNINITIALIZED: DecoratorSet = 1 << 21;
pub const IS_NOT_NULL: DecoratorSet = 1 << 22;

// == Arraycopy Decorators ==
pub const ARRAYCOPY_CHECKCAST: DecoratorSet = 1 << 23;
pub const ARRAYCOPY_DISJOINT: DecoratorSet = 1 << 24;
pub const ARRAYCOPY_ARRAYOF: DecoratorSet = 1 << 25;
pub const ARRAYCOPY_ATOMIC: DecoratorSet = 1 << 26;
pub const ARRAYCOPY_ALIGNED: DecoratorSet = 1 << 27;
pub const ARRAYCOPY_DECORATOR_MASK: DecoratorSet = ARRAYCOPY_CHECKCAST
    | ARRAYCOPY_DISJOINT
    | ARRAYCOPY_ARRAYOF
    | ARRAYCOPY_ATOMIC
    | ARRAYCOPY_ALIGNED;

// == Resolve Barrier Decorators ==
pub const ACCESS_READ: DecoratorSet = 1 << 28;
pub const ACCESS_WRITE: DecoratorSet = 1 << 29;
pub const DECORATOR_LAST: DecoratorSet = 1 << 29;

/// Compile-time / runtime decorator test (`HasDecorator<decorators, decorator>`).
#[inline]
pub const fn has_decorator(decorators: DecoratorSet, decorator: DecoratorSet) -> bool {
    (decorators & decorator) != 0
}

/// Applies HotSpot's `AccessInternal::DecoratorFixup` defaults:
/// - Reference strength defaults to `ON_STRONG_OOP_REF` when `INTERNAL_VALUE_IS_OOP` is set.
/// - Memory ordering defaults to `MO_UNORDERED`.
/// - Barrier strength defaults to `AS_NORMAL`.
#[inline]
pub const fn decorator_fixup(input_decorators: DecoratorSet, is_reference_type: bool) -> DecoratorSet {
    let with_oop = if is_reference_type {
        input_decorators | INTERNAL_VALUE_IS_OOP
    } else {
        input_decorators
    };
    let ref_strength = if (ON_DECORATOR_MASK & with_oop) == 0
        && (INTERNAL_VALUE_IS_OOP & with_oop) != 0
    {
        with_oop | ON_STRONG_OOP_REF
    } else {
        with_oop
    };
    let mo = if (MO_DECORATOR_MASK & ref_strength) == 0 {
        ref_strength | MO_UNORDERED
    } else {
        ref_strength
    };
    if (AS_DECORATOR_MASK & mo) == 0 {
        mo | AS_NORMAL
    } else {
        mo
    }
}

/// Verifies disjointness of mutually exclusive decorator groups (`Access::verify_decorators`).
#[inline]
pub const fn verify_decorator_consistency(decorators: DecoratorSet) -> bool {
    let barrier = decorators & AS_DECORATOR_MASK;
    let barrier_ok = barrier == 0 || barrier.is_power_of_two();
    let ref_str = decorators & ON_DECORATOR_MASK;
    let ref_ok = ref_str == 0 || ref_str.is_power_of_two();
    let mo = decorators & MO_DECORATOR_MASK;
    let mo_ok = mo == 0 || mo.is_power_of_two();
    let loc = decorators & IN_DECORATOR_MASK;
    let loc_ok = loc == 0 || loc.is_power_of_two();
    barrier_ok && ref_ok && mo_ok && loc_ok
}
