/*
 * Port of OpenJDK 25 HotSpot CDSEnumKlass
 * (share/cds/cdsEnumKlass.hpp / cdsEnumKlass.cpp)
 */

/// Enum constant preservation helper for CDS/AOT heap archiving (`CDSEnumKlass`).
pub struct CDSEnumKlass;

impl CDSEnumKlass {
    pub fn is_enum_super(super_name: Option<&str>) -> bool {
        super_name == Some("java/lang/Enum")
    }
}
