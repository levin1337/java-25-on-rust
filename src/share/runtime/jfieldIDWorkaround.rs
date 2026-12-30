/*
 * Port of OpenJDK 25 HotSpot jfieldIDWorkaround (share/runtime/jfieldIDWorkaround.hpp)
 *
 * Encodes instance and static `jfieldID`s into a single machine word using low
 * tag bits:
 *   - bit 0 (`CHECKED_BIT`): 1 if an instance field ID carries a klass hash
 *   - bit 1 (`INSTANCE_BIT`): 1 for instance field offset, 0 for static JNIid*
 *
 * Bit layout (MSB -> LSB):
 *   static:           [address : N-2]              [instance=0 : 1] [checked=0 : 1]
 *   instance raw:     [offset  : N-2]              [instance=1 : 1] [checked=0 : 1]
 *   instance checked: [klass_hash : N-9] [off : 7] [instance=1 : 1] [checked=1 : 1]
 */

/// Encoded JNI field identifier (`jfieldID`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct JFieldId(pub usize);

impl JFieldId {
    pub const NULL: Self = Self(0);

    #[inline]
    pub const fn is_null(self) -> bool {
        self.0 == 0
    }
}

/// HotSpot `jfieldIDWorkaround` — packs/unpacks static and instance `jfieldID`s.
pub struct JFieldIDWorkaround;

impl JFieldIDWorkaround {
    pub const CHECKED_BITS: usize = 1;
    pub const INSTANCE_BITS: usize = 1;
    pub const SMALL_OFFSET_BITS: usize = 7;

    pub const CHECKED_SHIFT: usize = 0;
    pub const INSTANCE_SHIFT: usize = Self::CHECKED_SHIFT + Self::CHECKED_BITS;
    pub const ADDRESS_SHIFT: usize = Self::INSTANCE_SHIFT + Self::INSTANCE_BITS;
    pub const OFFSET_SHIFT: usize = Self::ADDRESS_SHIFT;
    pub const KLASS_SHIFT: usize = Self::OFFSET_SHIFT + Self::SMALL_OFFSET_BITS;

    pub const CHECKED_MASK_IN_PLACE: usize = 1usize << Self::CHECKED_SHIFT;
    pub const INSTANCE_MASK_IN_PLACE: usize = 1usize << Self::INSTANCE_SHIFT;
    pub const SMALL_OFFSET_MASK: usize = (1usize << Self::SMALL_OFFSET_BITS) - 1;

    #[inline]
    pub const fn is_valid_jfieldid(id: JFieldId) -> bool {
        !id.is_null()
    }

    #[inline]
    pub const fn is_instance_jfieldid(id: JFieldId) -> bool {
        (id.0 & Self::INSTANCE_MASK_IN_PLACE) != 0
    }

    #[inline]
    pub const fn is_static_jfieldid(id: JFieldId) -> bool {
        !id.is_null() && !Self::is_instance_jfieldid(id)
    }

    #[inline]
    pub const fn is_checked_jfieldid(id: JFieldId) -> bool {
        (id.0 & Self::CHECKED_MASK_IN_PLACE) != 0
    }

    /// Encodes a static field pointer (`JNIid*`) as a `jfieldID`.
    #[inline]
    pub const fn to_static_jfieldid(jni_id_addr: usize) -> JFieldId {
        JFieldId(jni_id_addr << Self::ADDRESS_SHIFT)
    }

    /// Decodes a static field `jfieldID` back to its `JNIid*` address.
    #[inline]
    pub const fn from_static_jfieldid(id: JFieldId) -> usize {
        debug_assert!(Self::is_static_jfieldid(id));
        id.0 >> Self::ADDRESS_SHIFT
    }

    /// Encodes an instance field offset, optionally embedding a `klass_hash`
    /// when `verify_jni_fields` is enabled and `offset` fits in 7 bits.
    pub const fn to_instance_jfieldid(
        klass_hash: usize,
        offset: usize,
        verify_jni_fields: bool,
    ) -> JFieldId {
        if verify_jni_fields && offset <= Self::SMALL_OFFSET_MASK {
            let bits = (klass_hash << Self::KLASS_SHIFT)
                | ((offset & Self::SMALL_OFFSET_MASK) << Self::OFFSET_SHIFT)
                | Self::INSTANCE_MASK_IN_PLACE
                | Self::CHECKED_MASK_IN_PLACE;
            JFieldId(bits)
        } else {
            let bits = (offset << Self::OFFSET_SHIFT) | Self::INSTANCE_MASK_IN_PLACE;
            JFieldId(bits)
        }
    }

    /// Extracts the raw instance field byte offset from an instance `jfieldID`.
    #[inline]
    pub const fn from_instance_jfieldid(id: JFieldId) -> usize {
        debug_assert!(Self::is_instance_jfieldid(id));
        let shifted = id.0 >> Self::OFFSET_SHIFT;
        if Self::is_checked_jfieldid(id) {
            shifted & Self::SMALL_OFFSET_MASK
        } else {
            shifted
        }
    }

    /// Verifies that the embedded klass hash matches `expected_klass_hash` when checked.
    #[inline]
    pub const fn klass_hash_ok(expected_klass_hash: usize, id: JFieldId) -> bool {
        if !Self::is_checked_jfieldid(id) {
            return true;
        }
        let embedded = id.0 >> Self::KLASS_SHIFT;
        let mask = usize::MAX >> Self::KLASS_SHIFT;
        embedded == (expected_klass_hash & mask)
    }
}
