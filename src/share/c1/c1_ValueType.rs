/*
 * Port of OpenJDK 25 HotSpot c1_ValueType
 * (share/c1/c1_ValueType.hpp / c1_ValueType.cpp)
 */

/// HIR value type tag (`ValueTag`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ValueTag {
    IntTag,
    LongTag,
    FloatTag,
    DoubleTag,
    ObjectTag,
    AddressTag,
    MetaDataTag,
    VoidTag,
    IllegalTag,
}

/// Port of HotSpot C1 `ValueType` (including constant variants).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ValueType {
    Void,
    Int,
    IntConstant(i32),
    Long,
    LongConstant(i64),
    Float,
    FloatConstant(f32),
    Double,
    DoubleConstant(f64),
    Object,
    ObjectNull,
    ObjectConstant(usize),
    Address(i32),
    Metadata(usize),
    Illegal,
}

impl ValueType {
    #[inline]
    pub fn tag(&self) -> ValueTag {
        match self {
            ValueType::Void => ValueTag::VoidTag,
            ValueType::Int | ValueType::IntConstant(_) => ValueTag::IntTag,
            ValueType::Long | ValueType::LongConstant(_) => ValueTag::LongTag,
            ValueType::Float | ValueType::FloatConstant(_) => ValueTag::FloatTag,
            ValueType::Double | ValueType::DoubleConstant(_) => ValueTag::DoubleTag,
            ValueType::Object | ValueType::ObjectNull | ValueType::ObjectConstant(_) => {
                ValueTag::ObjectTag
            }
            ValueType::Address(_) => ValueTag::AddressTag,
            ValueType::Metadata(_) => ValueTag::MetaDataTag,
            ValueType::Illegal => ValueTag::IllegalTag,
        }
    }

    #[inline]
    pub fn size(&self) -> usize {
        match self.tag() {
            ValueTag::VoidTag | ValueTag::IllegalTag => 0,
            ValueTag::LongTag | ValueTag::DoubleTag => 2,
            _ => 1,
        }
    }

    #[inline]
    pub fn is_constant(&self) -> bool {
        matches!(
            self,
            ValueType::IntConstant(_)
                | ValueType::LongConstant(_)
                | ValueType::FloatConstant(_)
                | ValueType::DoubleConstant(_)
                | ValueType::ObjectNull
                | ValueType::ObjectConstant(_)
                | ValueType::Address(_)
                | ValueType::Metadata(_)
        )
    }

    #[inline]
    pub fn base(&self) -> Self {
        match self.tag() {
            ValueTag::VoidTag => ValueType::Void,
            ValueTag::IntTag => ValueType::Int,
            ValueTag::LongTag => ValueType::Long,
            ValueTag::FloatTag => ValueType::Float,
            ValueTag::DoubleTag => ValueType::Double,
            ValueTag::ObjectTag => ValueType::Object,
            ValueTag::AddressTag => ValueType::Address(0),
            ValueTag::MetaDataTag => ValueType::Metadata(0),
            ValueTag::IllegalTag => ValueType::Illegal,
        }
    }

    /// Lattice meet of two C1 HIR `ValueType`s.
    pub fn meet(&self, other: &Self) -> Self {
        if self == other {
            return *self;
        }
        if self.tag() == other.tag() {
            self.base()
        } else {
            ValueType::Illegal
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn value_type_meet_and_size() {
        assert_eq!(ValueType::LongConstant(5).size(), 2);
        assert_eq!(
            ValueType::IntConstant(1).meet(&ValueType::IntConstant(2)),
            ValueType::Int
        );
        assert_eq!(
            ValueType::IntConstant(1).meet(&ValueType::IntConstant(1)),
            ValueType::IntConstant(1)
        );
        assert_eq!(ValueType::Int.meet(&ValueType::Object), ValueType::Illegal);
    }
}
