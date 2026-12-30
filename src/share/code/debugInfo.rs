/*
 * Port of OpenJDK 25 HotSpot DebugInfo (ScopeValue hierarchy & MonitorValue)
 * (share/code/debugInfo.hpp / debugInfo.cpp)
 */

use super::location::Location;

/// Value descriptor for a local variable or expression stack slot at a safepoint (`ScopeValue`).
#[derive(Clone, Debug, PartialEq)]
pub enum ScopeValue {
    Location(Location),
    ConstantInt(i32),
    ConstantLong(i64),
    ConstantDouble(f64),
    ConstantOopRead { oop_index: i32 },
    ConstantOopWrite { oop_handle: usize },
    Object {
        id: i32,
        klass_index: i32,
        fields: Vec<ScopeValue>,
        is_root: bool,
    },
    ObjectMerge {
        id: i32,
        selector: Box<ScopeValue>,
        candidates: Vec<i32>,
    },
    AutoBoxObject {
        id: i32,
        klass_index: i32,
        fields: Vec<ScopeValue>,
        cached: bool,
    },
    Marker,
}

impl ScopeValue {
    pub fn is_location(&self) -> bool {
        matches!(self, ScopeValue::Location(_))
    }

    pub fn is_constant_int(&self) -> bool {
        matches!(self, ScopeValue::ConstantInt(_))
    }

    pub fn is_constant_long(&self) -> bool {
        matches!(self, ScopeValue::ConstantLong(_))
    }

    pub fn is_constant_double(&self) -> bool {
        matches!(self, ScopeValue::ConstantDouble(_))
    }

    pub fn is_constant_oop(&self) -> bool {
        matches!(
            self,
            ScopeValue::ConstantOopRead { .. } | ScopeValue::ConstantOopWrite { .. }
        )
    }

    pub fn is_object(&self) -> bool {
        matches!(
            self,
            ScopeValue::Object { .. } | ScopeValue::AutoBoxObject { .. }
        )
    }
}

/// Monitor locked at a compiled safepoint (`MonitorValue`).
#[derive(Clone, Debug, PartialEq)]
pub struct MonitorValue {
    pub owner: ScopeValue,
    pub basic_lock: Location,
    pub eliminated: bool,
}

impl MonitorValue {
    pub fn new(owner: ScopeValue, basic_lock: Location, eliminated: bool) -> Self {
        Self {
            owner,
            basic_lock,
            eliminated,
        }
    }
}
