/*
 * Port of OpenJDK 25 HotSpot PerfData (share/runtime/perfData.hpp / perfData.cpp)
 *
 * Implements jvmstat performance instrumentation counters:
 *   - `CounterNS` subsystem namespaces (`java.gc`, `sun.rt`, `sun.threads`, ...),
 *   - `PerfLongConstant`, `PerfLongVariable`, `PerfLongCounter`,
 *   - `PerfStringConstant`, `PerfStringVariable`,
 *   - `PerfDataManager` registry backed by `PerfMemory` (`hsperfdata`).
 */

use super::perfDataTypes::{perf_flags, PerfDataType, PerfUnits, PerfVariability};
use super::perfMemory::PerfMemory;
use std::collections::HashMap;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

/// HotSpot `CounterNS` — jvmstat counter namespace prefixes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CounterNS {
    JavaNs,
    ComNs,
    SunNs,
    JavaGc,
    ComGc,
    SunGc,
    JavaCi,
    ComCi,
    SunCi,
    JavaCls,
    ComCls,
    SunCls,
    JavaRt,
    ComRt,
    SunRt,
    JavaOs,
    ComOs,
    SunOs,
    JavaThreads,
    ComThreads,
    SunThreads,
    JavaThreadsCpuTime,
    ComThreadsCpuTime,
    SunThreadsCpuTime,
    JavaProperty,
    ComProperty,
    SunProperty,
    NullNs,
}

impl CounterNS {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::JavaNs => "java",
            Self::ComNs => "com",
            Self::SunNs => "sun",
            Self::JavaGc => "java.gc",
            Self::ComGc => "com.gc",
            Self::SunGc => "sun.gc",
            Self::JavaCi => "java.ci",
            Self::ComCi => "com.ci",
            Self::SunCi => "sun.ci",
            Self::JavaCls => "java.cls",
            Self::ComCls => "com.cls",
            Self::SunCls => "sun.cls",
            Self::JavaRt => "java.rt",
            Self::ComRt => "com.rt",
            Self::SunRt => "sun.rt",
            Self::JavaOs => "java.os",
            Self::ComOs => "com.os",
            Self::SunOs => "sun.os",
            Self::JavaThreads => "java.threads",
            Self::ComThreads => "com.threads",
            Self::SunThreads => "sun.threads",
            Self::JavaThreadsCpuTime => "java.threads.cpu_time",
            Self::ComThreadsCpuTime => "com.threads.cpu_time",
            Self::SunThreadsCpuTime => "sun.threads.cpu_time",
            Self::JavaProperty => "java.property",
            Self::ComProperty => "com.property",
            Self::SunProperty => "sun.property",
            Self::NullNs => "",
        }
    }

    pub fn format_name(self, name: &str) -> String {
        let prefix = self.as_str();
        if prefix.is_empty() {
            name.to_string()
        } else {
            format!("{prefix}.{name}")
        }
    }
}

/// Metadata shared by all `PerfData` items.
#[derive(Debug, Clone)]
pub struct PerfDataMeta {
    pub name: String,
    pub units: PerfUnits,
    pub variability: PerfVariability,
    pub data_type: PerfDataType,
    pub data_offset: Option<usize>,
}

/// Immutable 64-bit integer performance constant (`PerfLongConstant`).
#[derive(Debug)]
pub struct PerfLongConstant {
    meta: PerfDataMeta,
    value: i64,
}

impl PerfLongConstant {
    pub fn new(ns: CounterNS, name: &str, units: PerfUnits, value: i64) -> Self {
        let full_name = ns.format_name(name);
        let data_offset = PerfMemory::with_region(|r| {
            r.write_entry(
                &full_name,
                PerfDataType::Long as u8,
                perf_flags::SUPPORTED,
                units as u8,
                PerfVariability::Constant as u8,
                0,
                &value.to_ne_bytes(),
            )
            .map(|(_, d)| d)
        });
        Self {
            meta: PerfDataMeta {
                name: full_name,
                units,
                variability: PerfVariability::Constant,
                data_type: PerfDataType::Long,
                data_offset,
            },
            value,
        }
    }

    #[inline]
    pub fn get_value(&self) -> i64 {
        self.value
    }

    #[inline]
    pub fn name(&self) -> &str {
        &self.meta.name
    }
}

/// Modifiable 64-bit integer performance variable (`PerfLongVariable`).
#[derive(Debug)]
pub struct PerfLongVariable {
    meta: PerfDataMeta,
    value: AtomicI64,
}

impl PerfLongVariable {
    pub fn new(ns: CounterNS, name: &str, units: PerfUnits, initial: i64) -> Self {
        let full_name = ns.format_name(name);
        let data_offset = PerfMemory::with_region(|r| {
            r.write_entry(
                &full_name,
                PerfDataType::Long as u8,
                perf_flags::SUPPORTED,
                units as u8,
                PerfVariability::Variable as u8,
                0,
                &initial.to_ne_bytes(),
            )
            .map(|(_, d)| d)
        });
        Self {
            meta: PerfDataMeta {
                name: full_name,
                units,
                variability: PerfVariability::Variable,
                data_type: PerfDataType::Long,
                data_offset,
            },
            value: AtomicI64::new(initial),
        }
    }

    #[inline]
    pub fn get_value(&self) -> i64 {
        self.value.load(Ordering::Relaxed)
    }

    pub fn set_value(&self, val: i64) {
        self.value.store(val, Ordering::Relaxed);
        if let Some(off) = self.meta.data_offset {
            PerfMemory::with_region(|r| r.update_bytes(off, &val.to_ne_bytes()));
        }
    }

    pub fn inc(&self, val: i64) {
        let next = self.value.fetch_add(val, Ordering::Relaxed) + val;
        if let Some(off) = self.meta.data_offset {
            PerfMemory::with_region(|r| r.update_bytes(off, &next.to_ne_bytes()));
        }
    }

    #[inline]
    pub fn name(&self) -> &str {
        &self.meta.name
    }
}

/// Monotonically changing 64-bit performance counter (`PerfLongCounter`).
#[derive(Debug)]
pub struct PerfLongCounter {
    meta: PerfDataMeta,
    value: AtomicI64,
}

impl PerfLongCounter {
    pub fn new(ns: CounterNS, name: &str, units: PerfUnits, initial: i64) -> Self {
        let full_name = ns.format_name(name);
        let data_offset = PerfMemory::with_region(|r| {
            r.write_entry(
                &full_name,
                PerfDataType::Long as u8,
                perf_flags::SUPPORTED,
                units as u8,
                PerfVariability::Monotonic as u8,
                0,
                &initial.to_ne_bytes(),
            )
            .map(|(_, d)| d)
        });
        Self {
            meta: PerfDataMeta {
                name: full_name,
                units,
                variability: PerfVariability::Monotonic,
                data_type: PerfDataType::Long,
                data_offset,
            },
            value: AtomicI64::new(initial),
        }
    }

    #[inline]
    pub fn get_value(&self) -> i64 {
        self.value.load(Ordering::Relaxed)
    }

    pub fn inc(&self) {
        self.add(1);
    }

    pub fn add(&self, val: i64) {
        let next = self.value.fetch_add(val, Ordering::Relaxed) + val;
        if let Some(off) = self.meta.data_offset {
            PerfMemory::with_region(|r| r.update_bytes(off, &next.to_ne_bytes()));
        }
    }

    pub fn set_value(&self, val: i64) {
        self.value.store(val, Ordering::Relaxed);
        if let Some(off) = self.meta.data_offset {
            PerfMemory::with_region(|r| r.update_bytes(off, &val.to_ne_bytes()));
        }
    }

    #[inline]
    pub fn name(&self) -> &str {
        &self.meta.name
    }
}

/// Immutable string performance constant (`PerfStringConstant`).
#[derive(Debug)]
pub struct PerfStringConstant {
    meta: PerfDataMeta,
    value: String,
}

impl PerfStringConstant {
    pub fn new(ns: CounterNS, name: &str, value: &str) -> Self {
        let full_name = ns.format_name(name);
        let mut bytes = value.as_bytes().to_vec();
        bytes.push(0);
        let data_offset = PerfMemory::with_region(|r| {
            r.write_entry(
                &full_name,
                PerfDataType::Byte as u8,
                perf_flags::SUPPORTED,
                PerfUnits::String as u8,
                PerfVariability::Constant as u8,
                bytes.len(),
                &bytes,
            )
            .map(|(_, d)| d)
        });
        Self {
            meta: PerfDataMeta {
                name: full_name,
                units: PerfUnits::String,
                variability: PerfVariability::Constant,
                data_type: PerfDataType::Byte,
                data_offset,
            },
            value: value.to_string(),
        }
    }

    #[inline]
    pub fn get_value(&self) -> &str {
        &self.value
    }

    #[inline]
    pub fn name(&self) -> &str {
        &self.meta.name
    }
}

/// Modifiable fixed-capacity string performance variable (`PerfStringVariable`).
#[derive(Debug)]
pub struct PerfStringVariable {
    meta: PerfDataMeta,
    max_len: usize,
    value: Mutex<String>,
}

impl PerfStringVariable {
    pub fn new(ns: CounterNS, name: &str, max_len: usize, initial: &str) -> Self {
        let full_name = ns.format_name(name);
        let cap = max_len.max(initial.len()) + 1;
        let mut bytes = vec![0u8; cap];
        let copy_len = initial.len().min(cap - 1);
        bytes[..copy_len].copy_from_slice(&initial.as_bytes()[..copy_len]);
        let data_offset = PerfMemory::with_region(|r| {
            r.write_entry(
                &full_name,
                PerfDataType::Byte as u8,
                perf_flags::SUPPORTED,
                PerfUnits::String as u8,
                PerfVariability::Variable as u8,
                cap,
                &bytes,
            )
            .map(|(_, d)| d)
        });
        Self {
            meta: PerfDataMeta {
                name: full_name,
                units: PerfUnits::String,
                variability: PerfVariability::Variable,
                data_type: PerfDataType::Byte,
                data_offset,
            },
            max_len: cap - 1,
            value: Mutex::new(initial[..copy_len].to_string()),
        }
    }

    pub fn set_value(&self, s: &str) {
        let copy_len = s.len().min(self.max_len);
        let mut guard = self.value.lock().unwrap();
        guard.clear();
        guard.push_str(&s[..copy_len]);
        if let Some(off) = self.meta.data_offset {
            let mut bytes = vec![0u8; self.max_len + 1];
            bytes[..copy_len].copy_from_slice(&s.as_bytes()[..copy_len]);
            PerfMemory::with_region(|r| r.update_bytes(off, &bytes));
        }
    }

    pub fn get_value(&self) -> String {
        self.value.lock().unwrap().clone()
    }

    #[inline]
    pub fn name(&self) -> &str {
        &self.meta.name
    }
}

/// Polymorphic wrapper stored in `PerfDataManager`.
#[derive(Debug, Clone)]
pub enum PerfDataItem {
    LongConstant(Arc<PerfLongConstant>),
    LongVariable(Arc<PerfLongVariable>),
    LongCounter(Arc<PerfLongCounter>),
    StringConstant(Arc<PerfStringConstant>),
    StringVariable(Arc<PerfStringVariable>),
}

fn registry() -> &'static Mutex<HashMap<String, PerfDataItem>> {
    static REG: OnceLock<Mutex<HashMap<String, PerfDataItem>>> = OnceLock::new();
    REG.get_or_init(|| Mutex::new(HashMap::new()))
}

/// HotSpot `PerfDataManager` — factory & global registry for jvmstat counters.
pub struct PerfDataManager;

impl PerfDataManager {
    pub fn create_constant(
        ns: CounterNS,
        name: &str,
        units: PerfUnits,
        val: i64,
    ) -> Arc<PerfLongConstant> {
        let item = Arc::new(PerfLongConstant::new(ns, name, units, val));
        registry()
            .lock()
            .unwrap()
            .insert(item.name().to_string(), PerfDataItem::LongConstant(item.clone()));
        item
    }

    pub fn create_variable(
        ns: CounterNS,
        name: &str,
        units: PerfUnits,
        val: i64,
    ) -> Arc<PerfLongVariable> {
        let item = Arc::new(PerfLongVariable::new(ns, name, units, val));
        registry()
            .lock()
            .unwrap()
            .insert(item.name().to_string(), PerfDataItem::LongVariable(item.clone()));
        item
    }

    pub fn create_counter(
        ns: CounterNS,
        name: &str,
        units: PerfUnits,
        val: i64,
    ) -> Arc<PerfLongCounter> {
        let item = Arc::new(PerfLongCounter::new(ns, name, units, val));
        registry()
            .lock()
            .unwrap()
            .insert(item.name().to_string(), PerfDataItem::LongCounter(item.clone()));
        item
    }

    pub fn create_string_constant(
        ns: CounterNS,
        name: &str,
        val: &str,
    ) -> Arc<PerfStringConstant> {
        let item = Arc::new(PerfStringConstant::new(ns, name, val));
        registry().lock().unwrap().insert(
            item.name().to_string(),
            PerfDataItem::StringConstant(item.clone()),
        );
        item
    }

    pub fn create_string_variable(
        ns: CounterNS,
        name: &str,
        max_len: usize,
        val: &str,
    ) -> Arc<PerfStringVariable> {
        let item = Arc::new(PerfStringVariable::new(ns, name, max_len, val));
        registry().lock().unwrap().insert(
            item.name().to_string(),
            PerfDataItem::StringVariable(item.clone()),
        );
        item
    }

    pub fn exists(name: &str) -> bool {
        registry().lock().unwrap().contains_key(name)
    }

    pub fn count() -> usize {
        registry().lock().unwrap().len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::share::runtime::perfMemory::PERFDATA_MAGIC;

    #[test]
    fn test_perf_data_manager_and_hsperfdata_prologue() {
        PerfMemory::initialize();
        let prologue = PerfMemory::prologue();
        assert_eq!(prologue.magic, PERFDATA_MAGIC);
        assert!(prologue.is_valid());

        let ctr = PerfDataManager::create_counter(CounterNS::SunRt, "safepoints", PerfUnits::Events, 0);
        ctr.inc();
        ctr.add(4);
        assert_eq!(ctr.get_value(), 5);
        assert!(PerfDataManager::exists("sun.rt.safepoints"));

        let var = PerfDataManager::create_variable(CounterNS::JavaThreads, "live", PerfUnits::None, 1);
        var.set_value(12);
        assert_eq!(var.get_value(), 12);

        let sc = PerfDataManager::create_string_constant(CounterNS::JavaProperty, "java.vm.name", "OpenJDK 25 Rust");
        assert_eq!(sc.get_value(), "OpenJDK 25 Rust");
    }
}
