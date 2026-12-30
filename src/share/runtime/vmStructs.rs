/*
 * Port of OpenJDK 25 HotSpot VMStructs (share/runtime/vmStructs.hpp / vmStructs.cpp)
 *
 * Serviceability Agent (SA) reflection metadata tables describing VM C/Rust
 * struct field offsets, type sizes, integer/long constants, and exported VM
 * symbol addresses.
 */

/// Describes one field of a HotSpot VM struct (`VMStructEntry`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct VMStructEntry {
    pub type_name: &'static str,
    pub field_name: &'static str,
    pub type_string: &'static str,
    pub is_static: i32,
    pub offset: u64,
    pub address: usize,
}

/// Describes one HotSpot VM type (`VMTypeEntry`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct VMTypeEntry {
    pub type_name: &'static str,
    pub superclass_name: Option<&'static str>,
    pub is_oop_type: i32,
    pub is_integer_type: i32,
    pub is_unsigned: i32,
    pub size: u64,
}

/// Describes one 32-bit integer VM constant (`VMIntConstantEntry`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct VMIntConstantEntry {
    pub name: &'static str,
    pub value: i32,
}

/// Describes one 64-bit integer VM constant (`VMLongConstantEntry`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct VMLongConstantEntry {
    pub name: &'static str,
    pub value: u64,
}

/// Describes one exported VM address (`VMAddressEntry`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct VMAddressEntry {
    pub name: &'static str,
    pub value: usize,
}

/// Built-in core HotSpot SA type metadata table (`localHotSpotVMTypes`).
pub const LOCAL_HOTSPOT_VM_TYPES: &[VMTypeEntry] = &[
    VMTypeEntry {
        type_name: "oopDesc",
        superclass_name: None,
        is_oop_type: 0,
        is_integer_type: 0,
        is_unsigned: 0,
        size: 16,
    },
    VMTypeEntry {
        type_name: "Klass",
        superclass_name: Some("Metadata"),
        is_oop_type: 0,
        is_integer_type: 0,
        is_unsigned: 0,
        size: 208,
    },
    VMTypeEntry {
        type_name: "InstanceKlass",
        superclass_name: Some("Klass"),
        is_oop_type: 0,
        is_integer_type: 0,
        is_unsigned: 0,
        size: 464,
    },
    VMTypeEntry {
        type_name: "Method",
        superclass_name: Some("Metadata"),
        is_oop_type: 0,
        is_integer_type: 0,
        is_unsigned: 0,
        size: 88,
    },
    VMTypeEntry {
        type_name: "JavaThread",
        superclass_name: Some("Thread"),
        is_oop_type: 0,
        is_integer_type: 0,
        is_unsigned: 0,
        size: 1024,
    },
];

/// Built-in core HotSpot SA integer constants (`localHotSpotVMIntConstants`).
pub const LOCAL_HOTSPOT_VM_INT_CONSTANTS: &[VMIntConstantEntry] = &[
    VMIntConstantEntry {
        name: "PerfDataPrologue::major_version",
        value: 2,
    },
    VMIntConstantEntry {
        name: "PerfDataPrologue::minor_version",
        value: 0,
    },
    VMIntConstantEntry {
        name: "JNIHandles::local_tag",
        value: 0,
    },
    VMIntConstantEntry {
        name: "JNIHandles::global_tag",
        value: 1,
    },
    VMIntConstantEntry {
        name: "JNIHandles::weak_global_tag",
        value: 2,
    },
];

/// Built-in core HotSpot SA long constants (`localHotSpotVMLongConstants`).
pub const LOCAL_HOTSPOT_VM_LONG_CONSTANTS: &[VMLongConstantEntry] = &[
    VMLongConstantEntry {
        name: "PERFDATA_MAGIC",
        value: 0xCAFE_C0C0,
    },
    VMLongConstantEntry {
        name: "ContinuationEntry::DEFAULT_COOKIE",
        value: 0xC001_C001_CAFE_BABE,
    },
];

/// Built-in core HotSpot SA struct field descriptors (`localHotSpotVMStructs`).
pub const LOCAL_HOTSPOT_VM_STRUCTS: &[VMStructEntry] = &[
    VMStructEntry {
        type_name: "PerfDataPrologue",
        field_name: "magic",
        type_string: "jint",
        is_static: 0,
        offset: 0,
        address: 0,
    },
    VMStructEntry {
        type_name: "PerfDataPrologue",
        field_name: "used",
        type_string: "jint",
        is_static: 0,
        offset: 8,
        address: 0,
    },
    VMStructEntry {
        type_name: "PerfDataPrologue",
        field_name: "num_entries",
        type_string: "jint",
        is_static: 0,
        offset: 28,
        address: 0,
    },
];

/// HotSpot `VMStructs` lookup facade for the Serviceability Agent.
pub struct VMStructs;

impl VMStructs {
    pub fn local_hotspot_vm_structs() -> &'static [VMStructEntry] {
        LOCAL_HOTSPOT_VM_STRUCTS
    }

    pub fn local_hotspot_vm_types() -> &'static [VMTypeEntry] {
        LOCAL_HOTSPOT_VM_TYPES
    }

    pub fn local_hotspot_vm_int_constants() -> &'static [VMIntConstantEntry] {
        LOCAL_HOTSPOT_VM_INT_CONSTANTS
    }

    pub fn local_hotspot_vm_long_constants() -> &'static [VMLongConstantEntry] {
        LOCAL_HOTSPOT_VM_LONG_CONSTANTS
    }

    pub fn find_type(type_name: &str) -> Option<&'static VMTypeEntry> {
        LOCAL_HOTSPOT_VM_TYPES
            .iter()
            .find(|t| t.type_name == type_name)
    }

    pub fn find_int_constant(name: &str) -> Option<i32> {
        LOCAL_HOTSPOT_VM_INT_CONSTANTS
            .iter()
            .find(|c| c.name == name)
            .map(|c| c.value)
    }

    pub fn find_long_constant(name: &str) -> Option<u64> {
        LOCAL_HOTSPOT_VM_LONG_CONSTANTS
            .iter()
            .find(|c| c.name == name)
            .map(|c| c.value)
    }

    pub fn find_field(type_name: &str, field_name: &str) -> Option<&'static VMStructEntry> {
        LOCAL_HOTSPOT_VM_STRUCTS
            .iter()
            .find(|s| s.type_name == type_name && s.field_name == field_name)
    }
}
