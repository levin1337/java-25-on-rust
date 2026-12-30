/*
 * Port of OpenJDK 25 HotSpot JVMFlag (share/runtime/flags/jvmFlag.hpp / jvmFlag.cpp)
 *
 * Implements the JVM command-line & runtime flag registry, type system,
 * origin tracking (DEFAULT, COMMAND_LINE, ERGONOMIC, MANAGEMENT, etc.),
 * flag kind bitmasks, and error reporting.
 */

use parking_lot::RwLock;
use std::collections::BTreeMap;
use std::fmt;
use std::sync::OnceLock;

/// Records who most recently changed the value of a `JVMFlag`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum JVMFlagOrigin {
    DEFAULT = 0,
    COMMAND_LINE = 1,
    ENVIRON_VAR = 2,
    CONFIG_FILE = 3,
    MANAGEMENT = 4,
    ERGONOMIC = 5,
    ATTACH_ON_DEMAND = 6,
    INTERNAL = 7,
    JIMAGE_RESOURCE = 8,
}

impl JVMFlagOrigin {
    pub fn from_bits(bits: u32) -> Self {
        match bits & JVMFlag::VALUE_ORIGIN_MASK {
            1 => Self::COMMAND_LINE,
            2 => Self::ENVIRON_VAR,
            3 => Self::CONFIG_FILE,
            4 => Self::MANAGEMENT,
            5 => Self::ERGONOMIC,
            6 => Self::ATTACH_ON_DEMAND,
            7 => Self::INTERNAL,
            8 => Self::JIMAGE_RESOURCE,
            _ => Self::DEFAULT,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::DEFAULT => "default",
            Self::COMMAND_LINE => "command line",
            Self::ENVIRON_VAR => "environment",
            Self::CONFIG_FILE => "config file",
            Self::MANAGEMENT => "management",
            Self::ERGONOMIC => "ergonomic",
            Self::ATTACH_ON_DEMAND => "attach",
            Self::INTERNAL => "internal",
            Self::JIMAGE_RESOURCE => "jimage",
        }
    }
}

/// Error codes returned when querying, validating, or setting a `JVMFlag`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum JVMFlagError {
    SUCCESS = 0,
    MISSING_NAME = 1,
    MISSING_VALUE = 2,
    WRONG_FORMAT = 3,
    NON_WRITABLE = 4,
    OUT_OF_BOUNDS = 5,
    VIOLATES_CONSTRAINT = 6,
    INVALID_FLAG = 7,
    COMMAND_LINE_ONLY = 8,
    SET_ONLY_ONCE = 9,
    CONSTANT = 10,
    ERR_OTHER = 11,
}

impl JVMFlagError {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::SUCCESS => "SUCCESS",
            Self::MISSING_NAME => "MISSING_NAME",
            Self::MISSING_VALUE => "MISSING_VALUE",
            Self::WRONG_FORMAT => "WRONG_FORMAT",
            Self::NON_WRITABLE => "NON_WRITABLE",
            Self::OUT_OF_BOUNDS => "OUT_OF_BOUNDS",
            Self::VIOLATES_CONSTRAINT => "VIOLATES_CONSTRAINT",
            Self::INVALID_FLAG => "INVALID_FLAG",
            Self::COMMAND_LINE_ONLY => "COMMAND_LINE_ONLY",
            Self::SET_ONLY_ONCE => "SET_ONLY_ONCE",
            Self::CONSTANT => "CONSTANT",
            Self::ERR_OTHER => "ERR_OTHER",
        }
    }
}

/// Diagnostic message type when a locked or unavailable flag is referenced.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum JVMFlagMsgType {
    NONE = 0,
    DIAGNOSTIC_FLAG_BUT_LOCKED = 1,
    EXPERIMENTAL_FLAG_BUT_LOCKED = 2,
    DEVELOPER_FLAG_BUT_PRODUCT_BUILD = 3,
}

/// The HotSpot type tag for a `JVMFlag`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum JVMFlagType {
    Bool = 0,
    Int = 1,
    Uint = 2,
    Intx = 3,
    Uintx = 4,
    Uint64 = 5,
    SizeT = 6,
    Double = 7,
    Ccstr = 8,
    Ccstrlist = 9,
}

impl JVMFlagType {
    pub fn type_name(self) -> &'static str {
        match self {
            Self::Bool => "bool",
            Self::Int => "int",
            Self::Uint => "uint",
            Self::Intx => "intx",
            Self::Uintx => "uintx",
            Self::Uint64 => "uint64_t",
            Self::SizeT => "size_t",
            Self::Double => "double",
            Self::Ccstr => "ccstr",
            Self::Ccstrlist => "ccstrlist",
        }
    }
}

/// Typed runtime value stored in a `JVMFlag`.
#[derive(Debug, Clone, PartialEq)]
pub enum JVMFlagValue {
    Bool(bool),
    Int(i32),
    Uint(u32),
    Intx(isize),
    Uintx(usize),
    Uint64(u64),
    SizeT(usize),
    Double(f64),
    Ccstr(String),
    Ccstrlist(String),
}

impl JVMFlagValue {
    pub fn flag_type(&self) -> JVMFlagType {
        match self {
            Self::Bool(_) => JVMFlagType::Bool,
            Self::Int(_) => JVMFlagType::Int,
            Self::Uint(_) => JVMFlagType::Uint,
            Self::Intx(_) => JVMFlagType::Intx,
            Self::Uintx(_) => JVMFlagType::Uintx,
            Self::Uint64(_) => JVMFlagType::Uint64,
            Self::SizeT(_) => JVMFlagType::SizeT,
            Self::Double(_) => JVMFlagType::Double,
            Self::Ccstr(_) => JVMFlagType::Ccstr,
            Self::Ccstrlist(_) => JVMFlagType::Ccstrlist,
        }
    }
}

impl fmt::Display for JVMFlagValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Bool(v) => write!(f, "{v}"),
            Self::Int(v) => write!(f, "{v}"),
            Self::Uint(v) => write!(f, "{v}"),
            Self::Intx(v) => write!(f, "{v}"),
            Self::Uintx(v) => write!(f, "{v}"),
            Self::Uint64(v) => write!(f, "{v}"),
            Self::SizeT(v) => write!(f, "{v}"),
            Self::Double(v) => write!(f, "{v:.6}"),
            Self::Ccstr(s) | Self::Ccstrlist(s) => write!(f, "{s}"),
        }
    }
}

/// Metadata and live value of a single HotSpot JVM flag.
#[derive(Debug, Clone)]
pub struct JVMFlag {
    pub name: String,
    pub flag_type: JVMFlagType,
    pub value: JVMFlagValue,
    pub default_value: JVMFlagValue,
    pub flags: u32,
    pub doc: &'static str,
}

impl JVMFlag {
    pub const VALUE_ORIGIN_BITS: u32 = 4;
    pub const VALUE_ORIGIN_MASK: u32 = (1 << Self::VALUE_ORIGIN_BITS) - 1;

    pub const KIND_PRODUCT: u32 = 1 << 4;
    pub const KIND_MANAGEABLE: u32 = 1 << 5;
    pub const KIND_DIAGNOSTIC: u32 = 1 << 6;
    pub const KIND_EXPERIMENTAL: u32 = 1 << 7;
    pub const KIND_DEVELOP: u32 = 1 << 8;
    pub const KIND_PLATFORM_DEPENDENT: u32 = 1 << 9;
    pub const KIND_C1: u32 = 1 << 10;
    pub const KIND_C2: u32 = 1 << 11;
    pub const KIND_ARCH: u32 = 1 << 12;
    pub const KIND_LP64_PRODUCT: u32 = 1 << 13;
    pub const KIND_JVMCI: u32 = 1 << 14;
    pub const WAS_SET_ON_COMMAND_LINE: u32 = 1 << 17;
    pub const KIND_MASK: u32 = !(Self::VALUE_ORIGIN_MASK | Self::WAS_SET_ON_COMMAND_LINE);

    pub fn new(name: impl Into<String>, default_value: JVMFlagValue, kind_flags: u32, doc: &'static str) -> Self {
        let flag_type = default_value.flag_type();
        Self {
            name: name.into(),
            flag_type,
            value: default_value.clone(),
            default_value,
            flags: (kind_flags & Self::KIND_MASK) | (JVMFlagOrigin::DEFAULT as u32),
            doc,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn flag_type(&self) -> JVMFlagType {
        self.flag_type
    }

    pub fn type_string(&self) -> &'static str {
        self.flag_type.type_name()
    }

    pub fn is_ccstr(&self) -> bool {
        matches!(self.flag_type, JVMFlagType::Ccstr | JVMFlagType::Ccstrlist)
    }

    pub fn is_ccstrlist(&self) -> bool {
        self.flag_type == JVMFlagType::Ccstrlist
    }

    pub fn get_origin(&self) -> JVMFlagOrigin {
        JVMFlagOrigin::from_bits(self.flags)
    }

    pub fn set_origin(&mut self, origin: JVMFlagOrigin) {
        let origin_bits = origin as u32;
        if origin == JVMFlagOrigin::COMMAND_LINE {
            self.flags |= Self::WAS_SET_ON_COMMAND_LINE;
        }
        self.flags = (self.flags & !Self::VALUE_ORIGIN_MASK) | (origin_bits & Self::VALUE_ORIGIN_MASK);
    }

    pub fn is_default(&self) -> bool {
        self.get_origin() == JVMFlagOrigin::DEFAULT
    }

    pub fn is_ergonomic(&self) -> bool {
        self.get_origin() == JVMFlagOrigin::ERGONOMIC
    }

    pub fn is_command_line(&self) -> bool {
        (self.flags & Self::WAS_SET_ON_COMMAND_LINE) != 0
    }

    pub fn is_jimage_resource(&self) -> bool {
        self.get_origin() == JVMFlagOrigin::JIMAGE_RESOURCE
    }

    pub fn is_product(&self) -> bool {
        (self.flags & Self::KIND_PRODUCT) != 0
    }

    pub fn is_manageable(&self) -> bool {
        (self.flags & Self::KIND_MANAGEABLE) != 0
    }

    pub fn is_diagnostic(&self) -> bool {
        (self.flags & Self::KIND_DIAGNOSTIC) != 0
    }

    pub fn is_experimental(&self) -> bool {
        (self.flags & Self::KIND_EXPERIMENTAL) != 0
    }

    pub fn is_develop(&self) -> bool {
        (self.flags & Self::KIND_DEVELOP) != 0
    }

    pub fn is_writeable(&self) -> bool {
        self.is_manageable()
    }

    pub fn is_unlocker(&self) -> bool {
        self.name == "UnlockDiagnosticVMOptions" || self.name == "UnlockExperimentalVMOptions"
    }

    pub fn is_unlocked(&self, unlock_diagnostic: bool, unlock_experimental: bool) -> bool {
        if self.is_diagnostic() && !unlock_diagnostic {
            return false;
        }
        if self.is_experimental() && !unlock_experimental {
            return false;
        }
        true
    }

    pub fn locked_message(&self, unlock_diagnostic: bool, unlock_experimental: bool) -> JVMFlagMsgType {
        if self.is_diagnostic() && !unlock_diagnostic {
            JVMFlagMsgType::DIAGNOSTIC_FLAG_BUT_LOCKED
        } else if self.is_experimental() && !unlock_experimental {
            JVMFlagMsgType::EXPERIMENTAL_FLAG_BUT_LOCKED
        } else {
            JVMFlagMsgType::NONE
        }
    }

    pub fn flag_error_str(error: JVMFlagError) -> &'static str {
        error.as_str()
    }

    pub fn format_line(&self) -> String {
        let mut attrs = Vec::new();
        if self.is_product() {
            attrs.push("product");
        }
        if self.is_manageable() {
            attrs.push("manageable");
        }
        if self.is_diagnostic() {
            attrs.push("diagnostic");
        }
        if self.is_experimental() {
            attrs.push("experimental");
        }
        if self.is_develop() {
            attrs.push("develop");
        }
        let op = if self.is_default() { "=" } else { ":=" };
        format!(
            "{:>9} {:<40} {} {:<20} {{{}}} {{{}}}",
            self.type_string(),
            self.name,
            op,
            self.value,
            attrs.join(" "),
            self.get_origin().as_str()
        )
    }
}

/// Global registry of all JVM flags.
pub struct JVMFlagRegistry {
    flags: BTreeMap<String, JVMFlag>,
}

static GLOBAL_FLAG_REGISTRY: OnceLock<RwLock<JVMFlagRegistry>> = OnceLock::new();

impl JVMFlagRegistry {
    fn init_default() -> Self {
        let mut reg = Self {
            flags: BTreeMap::new(),
        };
        let defaults: Vec<JVMFlag> = vec![
            JVMFlag::new("UnlockDiagnosticVMOptions", JVMFlagValue::Bool(false), JVMFlag::KIND_PRODUCT, "Enable processing of flags relating to field diagnostics"),
            JVMFlag::new("UnlockExperimentalVMOptions", JVMFlagValue::Bool(false), JVMFlag::KIND_PRODUCT, "Enable processing of experimental flags"),
            JVMFlag::new("UseCompressedOops", JVMFlagValue::Bool(true), JVMFlag::KIND_LP64_PRODUCT | JVMFlag::KIND_PRODUCT, "Use 32-bit object references in 64-bit VM"),
            JVMFlag::new("UseCompressedClassPointers", JVMFlagValue::Bool(true), JVMFlag::KIND_LP64_PRODUCT | JVMFlag::KIND_PRODUCT, "Use 32-bit class pointers in 64-bit VM"),
            JVMFlag::new("ObjectAlignmentInBytes", JVMFlagValue::Intx(8), JVMFlag::KIND_LP64_PRODUCT | JVMFlag::KIND_PRODUCT, "Default object alignment in bytes, 8 is minimum"),
            JVMFlag::new("InitialHeapSize", JVMFlagValue::SizeT(16 * 1024 * 1024), JVMFlag::KIND_PRODUCT, "Initial heap size (in bytes)"),
            JVMFlag::new("MaxHeapSize", JVMFlagValue::SizeT(256 * 1024 * 1024), JVMFlag::KIND_PRODUCT, "Maximum heap size (in bytes)"),
            JVMFlag::new("ThreadStackSize", JVMFlagValue::Intx(1024), JVMFlag::KIND_PRODUCT, "Thread Stack Size (in Kbytes)"),
            JVMFlag::new("VMThreadStackSize", JVMFlagValue::Intx(1024), JVMFlag::KIND_PRODUCT, "Non-Java Thread Stack Size (in Kbytes)"),
            JVMFlag::new("ActiveProcessorCount", JVMFlagValue::Int(-1), JVMFlag::KIND_PRODUCT, "Specify the CPU count the VM should use"),
            JVMFlag::new("LockingMode", JVMFlagValue::Int(2), JVMFlag::KIND_PRODUCT, "Select locking mode: 0=LM_MONITOR, 2=LM_LIGHTWEIGHT"),
            JVMFlag::new("TieredCompilation", JVMFlagValue::Bool(true), JVMFlag::KIND_PRODUCT, "Enable tiered compilation"),
            JVMFlag::new("CICompilerCount", JVMFlagValue::Intx(2), JVMFlag::KIND_PRODUCT, "Number of compiler threads to run"),
            JVMFlag::new("CompileThreshold", JVMFlagValue::Intx(10000), JVMFlag::KIND_PRODUCT, "Number of interpreted method invocations before (re-)compiling"),
            JVMFlag::new("ReservedCodeCacheSize", JVMFlagValue::Uintx(240 * 1024 * 1024), JVMFlag::KIND_PRODUCT, "Reserved code cache size (in bytes)"),
            JVMFlag::new("PrintFlagsFinal", JVMFlagValue::Bool(false), JVMFlag::KIND_PRODUCT, "Print all VM flags after argument and ergonomic processing"),
            JVMFlag::new("PrintFlagsInitial", JVMFlagValue::Bool(false), JVMFlag::KIND_PRODUCT, "Print all VM flags before argument processing and exit VM"),
            JVMFlag::new("HeapDumpOnOutOfMemoryError", JVMFlagValue::Bool(false), JVMFlag::KIND_PRODUCT | JVMFlag::KIND_MANAGEABLE, "Dump heap to file when java.lang.OutOfMemoryError is thrown"),
            JVMFlag::new("HeapDumpPath", JVMFlagValue::Ccstr(String::new()), JVMFlag::KIND_PRODUCT | JVMFlag::KIND_MANAGEABLE, "When HeapDumpOnOutOfMemoryError is on, the path to dump file"),
            JVMFlag::new("SafepointTimeout", JVMFlagValue::Bool(false), JVMFlag::KIND_PRODUCT, "Time out and warn or fail after SafepointTimeoutDelay milliseconds"),
            JVMFlag::new("SafepointTimeoutDelay", JVMFlagValue::Intx(10000), JVMFlag::KIND_PRODUCT, "Delay in milliseconds for option SafepointTimeout"),
            JVMFlag::new("GuaranteedSafepointInterval", JVMFlagValue::Intx(1000), JVMFlag::KIND_DIAGNOSTIC, "Guarantee a safepoint at least every so many milliseconds"),
            JVMFlag::new("MonitorDeflationMax", JVMFlagValue::Intx(1000000), JVMFlag::KIND_DIAGNOSTIC, "Maximum number of monitors to deflate per pass"),
            JVMFlag::new("AsyncDeflationInterval", JVMFlagValue::Intx(250), JVMFlag::KIND_DIAGNOSTIC, "Async deflate idle monitors every so many milliseconds"),
            JVMFlag::new("ContendedPaddingWidth", JVMFlagValue::Intx(128), JVMFlag::KIND_PRODUCT, "How many bytes to pad the fields/classes marked @Contended with"),
            JVMFlag::new("UseNewCode", JVMFlagValue::Bool(false), JVMFlag::KIND_DIAGNOSTIC, "Testing only: Use the new version while testing"),
            JVMFlag::new("VerifyBeforeGC", JVMFlagValue::Bool(false), JVMFlag::KIND_DIAGNOSTIC, "Verify memory system before GC"),
            JVMFlag::new("VerifyAfterGC", JVMFlagValue::Bool(false), JVMFlag::KIND_DIAGNOSTIC, "Verify memory system after GC"),
            JVMFlag::new("UseZGC", JVMFlagValue::Bool(false), JVMFlag::KIND_PRODUCT, "Use the Z garbage collector"),
            JVMFlag::new("UseG1GC", JVMFlagValue::Bool(true), JVMFlag::KIND_PRODUCT, "Use the Garbage-First garbage collector"),
            JVMFlag::new("UseSerialGC", JVMFlagValue::Bool(false), JVMFlag::KIND_PRODUCT, "Use the Serial garbage collector"),
            JVMFlag::new("UseParallelGC", JVMFlagValue::Bool(false), JVMFlag::KIND_PRODUCT, "Use the Parallel garbage collector"),
            JVMFlag::new("EnableJVMCI", JVMFlagValue::Bool(false), JVMFlag::KIND_EXPERIMENTAL | JVMFlag::KIND_JVMCI, "Enable JVMCI"),
            JVMFlag::new("TraceExceptions", JVMFlagValue::Bool(false), JVMFlag::KIND_DEVELOP, "Trace exceptions"),
            JVMFlag::new("SafepointALot", JVMFlagValue::Bool(false), JVMFlag::KIND_DEVELOP, "Generate a lot of safepoints"),
            JVMFlag::new("HandshakeALot", JVMFlagValue::Bool(false), JVMFlag::KIND_DIAGNOSTIC, "Generate a lot of handshakes"),
        ];
        for flag in defaults {
            reg.flags.insert(flag.name.clone(), flag);
        }
        reg
    }

    pub fn global() -> &'static RwLock<JVMFlagRegistry> {
        GLOBAL_FLAG_REGISTRY.get_or_init(|| RwLock::new(Self::init_default()))
    }

    pub fn register(&mut self, flag: JVMFlag) {
        self.flags.insert(flag.name.clone(), flag);
    }

    pub fn find_declared(&self, name: &str) -> Option<&JVMFlag> {
        self.flags.get(name)
    }

    pub fn find_declared_mut(&mut self, name: &str) -> Option<&mut JVMFlag> {
        self.flags.get_mut(name)
    }

    pub fn unlock_diagnostic(&self) -> bool {
        matches!(
            self.flags.get("UnlockDiagnosticVMOptions").map(|f| &f.value),
            Some(JVMFlagValue::Bool(true))
        )
    }

    pub fn unlock_experimental(&self) -> bool {
        matches!(
            self.flags.get("UnlockExperimentalVMOptions").map(|f| &f.value),
            Some(JVMFlagValue::Bool(true))
        )
    }

    pub fn find(&self, name: &str, allow_locked: bool) -> Option<&JVMFlag> {
        let flag = self.flags.get(name)?;
        if !allow_locked && !flag.is_unlocked(self.unlock_diagnostic(), self.unlock_experimental()) {
            return None;
        }
        Some(flag)
    }

    pub fn all_flags(&self) -> Vec<JVMFlag> {
        self.flags.values().cloned().collect()
    }

    pub fn len(&self) -> usize {
        self.flags.len()
    }

    pub fn is_empty(&self) -> bool {
        self.flags.is_empty()
    }
}

/// Convenience functions mirroring `JVMFlag::find_flag` / `JVMFlag::find_declared_flag`.
pub fn find_flag(name: &str) -> Option<JVMFlag> {
    JVMFlagRegistry::global().read().find(name, false).cloned()
}

pub fn find_declared_flag(name: &str) -> Option<JVMFlag> {
    JVMFlagRegistry::global().read().find_declared(name).cloned()
}

pub fn register_flag(flag: JVMFlag) {
    JVMFlagRegistry::global().write().register(flag);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_flag_origin_and_command_line_bit() {
        let mut flag = JVMFlag::new(
            "TestFlag",
            JVMFlagValue::Intx(42),
            JVMFlag::KIND_PRODUCT,
            "test",
        );
        assert!(flag.is_default());
        assert!(!flag.is_command_line());

        flag.set_origin(JVMFlagOrigin::COMMAND_LINE);
        assert_eq!(flag.get_origin(), JVMFlagOrigin::COMMAND_LINE);
        assert!(flag.is_command_line());

        // Subsequent ergonomic update preserves WAS_SET_ON_COMMAND_LINE
        flag.set_origin(JVMFlagOrigin::ERGONOMIC);
        assert_eq!(flag.get_origin(), JVMFlagOrigin::ERGONOMIC);
        assert!(flag.is_ergonomic());
        assert!(flag.is_command_line());
    }

    #[test]
    fn test_registry_lookup_and_locking() {
        let reg = JVMFlagRegistry::global().read();
        assert!(reg.find("UseCompressedOops", false).is_some());
        assert!(reg.find_declared("GuaranteedSafepointInterval").is_some());
        assert_eq!(
            reg.find_declared("GuaranteedSafepointInterval")
                .unwrap()
                .locked_message(false, false),
            JVMFlagMsgType::DIAGNOSTIC_FLAG_BUT_LOCKED
        );
        assert_eq!(
            reg.find_declared("EnableJVMCI")
                .unwrap()
                .locked_message(false, false),
            JVMFlagMsgType::EXPERIMENTAL_FLAG_BUT_LOCKED
        );
    }
}
