//! Natives behind `sun.management.*` (java.management MXBean implementations)
//! and `sun.tools.attach.*`. Diagnostics-oriented: counters that have no
//! direct equivalent in this runtime return 0/empty rather than failing.

use crate::share::{
    classfile::classLoader::ClassLoader,
    interpreter::bytecodeInterpreter::Value,
    oops::instanceOop::InstanceOop,
    oops::objArrayOop::ObjArrayOop,
    services::writeableFlags::{JvmFlag, JvmFlagOrigin, WriteableFlags},
};
use std::io;

fn invalid(message: &'static str) -> io::Error {
    io::Error::other(message)
}

fn long_arg(arguments: &[Value], i: usize) -> i64 {
    match arguments.get(i).copied().unwrap_or(Value::Null) {
        Value::Long(v) => v,
        Value::Int(v) => i64::from(v),
        _ => 0,
    }
}

fn int_arg(arguments: &[Value], i: usize) -> i32 {
    match arguments.get(i).copied().unwrap_or(Value::Null) {
        Value::Int(v) => v,
        Value::Long(v) => v as i32,
        _ => 0,
    }
}

fn obj_arg<'a>(arguments: &[Value<'a>], i: usize) -> Option<usize> {
    match arguments.get(i).copied().unwrap_or(Value::Null) {
        Value::Object(h) => Some(h),
        _ => None,
    }
}

fn uptime_ms() -> i64 {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    START.get_or_init(std::time::Instant::now).elapsed().as_millis() as i64
}

#[cfg(windows)]
fn process_id() -> i64 {
    unsafe extern "system" {
        fn GetCurrentProcessId() -> u32;
    }
    unsafe { GetCurrentProcessId() as i64 }
}

#[cfg(not(windows))]
fn process_id() -> i64 {
    0
}

fn set_long_array(loader: &ClassLoader, handle: usize, values: &[i64]) -> io::Result<()> {
    let mut arrays = loader.arrays.borrow_mut();
    let Some(crate::share::oops::typeArrayOop::TypeArrayOop::Long(arr)) = arrays.get_mut(handle)
    else {
        return Err(invalid("Expected long[]"));
    };
    for (i, v) in values.iter().enumerate() {
        if i < arr.len() {
            arr[i] = *v;
        }
    }
    Ok(())
}

/// java.desktop ID-caching natives (`initIDs` in java.awt.*, sun.awt.*,
/// sun.java2d.*, javax/swing, com.sun.imageio, ...). In HotSpot these store
/// field/method IDs obtained via JNI; our natives resolve members by name, so
/// they are genuine no-ops.
pub(crate) fn is_desktop_init_ids(owner: &[u8], name: &[u8]) -> bool {
    name == b"initIDs"
        && (owner.starts_with(b"java/awt/")
            || owner.starts_with(b"sun/awt/")
            || owner.starts_with(b"sun/java2d/")
            || owner.starts_with(b"javax/swing/")
            || owner.starts_with(b"com/sun/java/swing/")
            || owner.starts_with(b"java/beans/")
            || owner.starts_with(b"java/print/")
            || owner.starts_with(b"javax/print/")
            || owner.starts_with(b"sun/print/")
            || owner.starts_with(b"com/sun/imageio/")
            || owner.starts_with(b"com/sun/media/")
            || owner == b"java/lang/instrument/Instrumentation")
}

pub(crate) fn is_owner(owner: &[u8]) -> bool {
    owner.starts_with(b"sun/management/")
        || owner.starts_with(b"com/sun/management/internal/")
        || owner.starts_with(b"sun/tools/attach/")
        || owner.starts_with(b"sun/instrument/")
        || owner == b"java/lang/instrument/Instrumentation"
        || owner == b"jdk/jfr/internal/JVM"
}

pub(crate) fn dispatcher<'a>(
    loader: &ClassLoader<'a>,
    owner: &[u8],
    name: &[u8],
    _descriptor: &[u8],
    arguments: &[Value<'a>],
    output: &mut dyn std::io::Write,
    depth: usize,
) -> io::Result<Option<Value<'a>>> {
    let result = match (owner, name) {
        // ---- sun.management.VMManagementImpl ----
        (b"sun/management/VMManagementImpl", b"getProcessId") => Value::Long(process_id()),
        (b"sun/management/VMManagementImpl", b"getUptime0") => Value::Long(uptime_ms()),
        (b"sun/management/VMManagementImpl", b"getStartupTime") => {
            // Approximate JVM start as process start minus uptime is unknown;
            // use a fixed epoch offset of uptime.
            Value::Long(uptime_ms())
        }
        (b"sun/management/VMManagementImpl", b"getVersion0") => {
            Value::HostString(loader.storage.alloc_str("25-rust"))
        }
        (b"sun/management/VMManagementImpl", b"getVmArguments0") => {
            // Return the VM args we were launched with.
            let args: Vec<String> = std::env::args().skip(1).collect();
            let text = args.join(" ");
            Value::HostString(loader.storage.alloc_str(&text))
        }
        (b"sun/management/VMManagementImpl", b"getAvailableProcessors") => {
            Value::Int(std::thread::available_parallelism().map(|n| n.get() as i32).unwrap_or(1))
        }
        (b"sun/management/VMManagementImpl", b"getTotalThreadCount")
        | (b"sun/management/VMManagementImpl", b"getLiveThreadCount") => Value::Int(1),
        (b"sun/management/VMManagementImpl", b"getDaemonThreadCount") => Value::Int(0),
        (b"sun/management/VMManagementImpl", b"getPeakThreadCount") => Value::Int(1),
        (b"sun/management/VMManagementImpl", b"getLoadedClassSize")
        | (b"sun/management/VMManagementImpl", b"getUnloadedClassSize")
        | (b"sun/management/VMManagementImpl", b"getMethodDataSize") => Value::Long(0),
        (b"sun/management/VMManagementImpl", b"getInitializedClassCount")
        | (b"sun/management/VMManagementImpl", b"getTotalClassCount")
        | (b"sun/management/VMManagementImpl", b"getUnloadedClassCount") => Value::Long(0),
        (b"sun/management/VMManagementImpl", b"getClassInitializationTime")
        | (b"sun/management/VMManagementImpl", b"getClassLoadingTime")
        | (b"sun/management/VMManagementImpl", b"getClassVerificationTime")
        | (b"sun/management/VMManagementImpl", b"getTotalCompileTime")
        | (b"sun/management/VMManagementImpl", b"getSafepointCount")
        | (b"sun/management/VMManagementImpl", b"getSafepointSyncTime")
        | (b"sun/management/VMManagementImpl", b"getTotalSafepointTime")
        | (b"sun/management/VMManagementImpl", b"getTotalApplicationNonStoppedTime") => {
            Value::Long(0)
        }
        (b"sun/management/VMManagementImpl", b"getVerboseClass")
        | (b"sun/management/VMManagementImpl", b"getVerboseGC")
        | (b"sun/management/VMManagementImpl", b"isThreadAllocatedMemoryEnabled")
        | (b"sun/management/VMManagementImpl", b"isThreadContentionMonitoringEnabled")
        | (b"sun/management/VMManagementImpl", b"isThreadCpuTimeEnabled") => Value::Int(0),
        (b"sun/management/VMManagementImpl", b"initOptionalSupportFields") => Value::Null,
        (b"sun/management/VMManagementImpl", b"setVerboseClass")
        | (b"sun/management/VMManagementImpl", b"setVerboseGC") => Value::Null,
        (b"sun/management/ClassLoadingImpl", b"setVerboseClass") => Value::Null,
        (b"sun/management/MemoryImpl", b"setVerboseGC") => Value::Null,

        // ---- sun.management.ThreadImpl / HotspotThread ----
        (b"sun/management/ThreadImpl", b"getThreads")
        | (b"sun/management/ThreadImpl", b"findDeadlockedThreads0")
        | (b"sun/management/ThreadImpl", b"findMonitorDeadlockedThreads0") => Value::Null,
        (b"sun/management/ThreadImpl", b"getTotalThreadAllocatedMemory") => Value::Long(0),
        (b"sun/management/ThreadImpl", b"dumpThreads0")
        | (b"sun/management/ThreadImpl", b"getThreadInfo1")
        | (b"sun/management/ThreadImpl", b"getThreadTotalCpuTime1")
        | (b"sun/management/ThreadImpl", b"getThreadUserCpuTime1")
        | (b"sun/management/ThreadImpl", b"getThreadAllocatedMemory1") => {
            // Fill the provided long[] result with zeros.
            if let Some(h) = obj_arg(arguments, 0) {
                let _ = set_long_array(loader, h, &[]);
            }
            Value::Null
        }
        (b"sun/management/ThreadImpl", b"getThreadTotalCpuTime0")
        | (b"sun/management/ThreadImpl", b"getThreadUserCpuTime0")
        | (b"sun/management/ThreadImpl", b"getThreadAllocatedMemory0")
        | (b"sun/management/ThreadImpl", b"resetContentionTimes0") => Value::Long(0),
        (b"sun/management/ThreadImpl", b"resetPeakThreadCount0") => Value::Null,
        (b"sun/management/ThreadImpl", b"setThreadAllocatedMemoryEnabled0")
        | (b"sun/management/ThreadImpl", b"setThreadContentionMonitoringEnabled0")
        | (b"sun/management/ThreadImpl", b"setThreadCpuTimeEnabled0") => Value::Null,
        (b"sun/management/HotspotThread", b"getInternalThreadCount") => Value::Int(1),
        (b"sun/management/HotspotThread", b"getInternalThreadTimes0") => {
            if let Some(h) = obj_arg(arguments, 0) {
                let _ = set_long_array(loader, h, &[]);
            }
            Value::Null
        }

        // ---- sun.management.GarbageCollectorImpl ----
        // Per-collector granularity is unavailable (single global GC
        // counter); these return VM-wide totals, the best available
        // approximation of JMM_GC_COUNT / JMM_GC_TIME.
        (b"sun/management/GarbageCollectorImpl", b"getCollectionCount") => {
            Value::Long(crate::share::services::management::Management::global().gc_count() as i64)
        }
        (b"sun/management/GarbageCollectorImpl", b"getCollectionTime") => {
            Value::Long(crate::share::services::management::Management::global().gc_time_ms() as i64)
        }

        // ---- sun.management.MemoryImpl / MemoryPoolImpl / MemoryManagerImpl ----
        (b"sun/management/MemoryImpl", b"getMemoryManagers0")
        | (b"sun/management/MemoryPoolImpl", b"getMemoryManagers0")
        | (b"sun/management/MemoryPoolImpl", b"getMemoryPools0")
        | (b"sun/management/MemoryManagerImpl", b"getMemoryPools0") => Value::Null,
        (b"sun/management/MemoryPoolImpl", b"getUsage0")
        | (b"sun/management/MemoryPoolImpl", b"getPeakUsage0")
        | (b"sun/management/MemoryPoolImpl", b"getCollectionUsage0") => Value::Null,
        (b"sun/management/MemoryPoolImpl", b"resetPeakUsage0")
        | (b"sun/management/MemoryPoolImpl", b"setCollectionThreshold0")
        | (b"sun/management/MemoryPoolImpl", b"setUsageThreshold0")
        | (b"sun/management/MemoryPoolImpl", b"setPoolCollectionSensor")
        | (b"sun/management/MemoryPoolImpl", b"setPoolUsageSensor") => Value::Null,

        // ---- sun.tools.attach (AttachProviderImpl.c port) ----
        (b"sun/tools/attach/AttachProviderImpl", b"enumProcesses") => {
            // ([I max) -> fills arr with pids, returns count
            let arr = arguments.first().copied().unwrap_or(Value::Null);
            let max = int_arg(arguments, 1);
            let n = attach::enum_processes(max);
            if let Value::PrimitiveArray(h) = arr {
                let mut arrays = loader.arrays.borrow_mut();
                if let Some(crate::share::oops::typeArrayOop::TypeArrayOop::Int(dst)) =
                    arrays.get_mut(h)
                {
                    for (i, &pid) in n.iter().enumerate() {
                        if i < dst.len() { dst[i] = pid; }
                    }
                }
            }
            Value::Int(n.len() as i32)
        }
        (b"sun/tools/attach/AttachProviderImpl", b"isLibraryLoadedByProcess") => {
            // (String lib, int pid) -> boolean
            let lib = string_arg(loader, arguments, 0).unwrap_or_default();
            let pid = int_arg(arguments, 1);
            Value::Int(attach::library_loaded(pid, &lib) as i32)
        }
        (b"sun/tools/attach/AttachProviderImpl", b"tempPath") => {
            match attach::temp_path() {
                Some(t) => Value::HostString(loader.storage.alloc_str(&t)),
                None => Value::Null,
            }
        }
        (b"sun/tools/attach/AttachProviderImpl", b"volumeFlags") => {
            let vol = string_arg(loader, arguments, 0).unwrap_or_default();
            Value::Long(attach::volume_flags(&vol) as i64)
        }
        (b"sun/tools/attach/VirtualMachineImpl", b"init") => Value::Null,
        (b"sun/tools/attach/VirtualMachineImpl", b"closePipe")
        | (b"sun/tools/attach/VirtualMachineImpl", b"closeProcess")
        | (b"sun/tools/attach/VirtualMachineImpl", b"connectPipe")
        | (b"sun/tools/attach/VirtualMachineImpl", b"createPipe")
        | (b"sun/tools/attach/VirtualMachineImpl", b"enqueue")
        | (b"sun/tools/attach/VirtualMachineImpl", b"generateStub")
        | (b"sun/tools/attach/VirtualMachineImpl", b"openProcess")
        | (b"sun/tools/attach/VirtualMachineImpl", b"readPipe")
        | (b"sun/tools/attach/VirtualMachineImpl", b"writePipe") => Value::Null,

        // ---- sun.instrument.InstrumentationImpl (java.lang.instrument) ----
        (b"sun/instrument/InstrumentationImpl", b"isRetransformClassesSupported0") => Value::Int(0),
        (b"sun/instrument/InstrumentationImpl", b"setHasRetransformableTransformers")
        | (b"sun/instrument/InstrumentationImpl", b"setHasTransformers")
        | (b"sun/instrument/InstrumentationImpl", b"setNativeMethodPrefixes")
        | (b"sun/instrument/InstrumentationImpl", b"appendToClassLoaderSearch0")
        | (b"sun/instrument/InstrumentationImpl", b"redefineClasses0")
        | (b"sun/instrument/InstrumentationImpl", b"retransformClasses0")
        | (b"sun/instrument/InstrumentationImpl", b"loadAgent0") => Value::Null,
        (b"sun/instrument/InstrumentationImpl", b"getObjectSize0") => Value::Long(0),
        (b"sun/instrument/InstrumentationImpl", b"isModifiableClass0") => Value::Int(0),
        (b"sun/instrument/InstrumentationImpl", b"jarFile") => Value::Null,
        (b"sun/instrument/InstrumentationImpl", b"getAllLoadedClasses0")
        | (b"sun/instrument/InstrumentationImpl", b"getInitiatedClasses0") => Value::Null,

        // ---- java.lang.instrument ----
        (b"java/lang/instrument/Instrumentation", _) => Value::Null,
        (b"jdk/jfr/internal/JVM", b"isAvailable") => Value::Int(0),
        (b"jdk/jfr/internal/JVM", b"getPid") => Value::Long(process_id()),
        (b"jdk/jfr/internal/JVM", b"nanosNow") => {
            let ns = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos() as i64)
                .unwrap_or(0);
            Value::Long(ns)
        }
        (b"jdk/jfr/internal/JVM", b"counterTime")
        | (b"jdk/jfr/internal/JVM", b"getTicksFrequency")
        | (b"jdk/jfr/internal/JVM", b"getTimeConversionFactor") => Value::Long(1_000_000),
        (b"jdk/jfr/internal/JVM", b"getThreadId") => Value::Long(1),
        (b"jdk/jfr/internal/JVM", b"getClassId")
        | (b"jdk/jfr/internal/JVM", b"getTypeId") => Value::Long(0),
        (b"jdk/jfr/internal/JVM", b"isProduct") => Value::Int(0),
        (b"jdk/jfr/internal/JVM", b"isRecording") => Value::Int(0),
        (b"jdk/jfr/internal/JVM", b"isContainerized") => Value::Int(0),
        (b"jdk/jfr/internal/JVM", b"getDumpPath")
        | (b"jdk/jfr/internal/JVM", b"getConfiguration") => Value::Null,

        // ---- com.sun.management.internal.OperatingSystemImpl ----
        (b"com/sun/management/internal/OperatingSystemImpl", b"initialize0") => Value::Null,
        (b"com/sun/management/internal/OperatingSystemImpl", b"getTotalMemorySize0") => {
            Value::Long(os_memory().0 as i64)
        }
        (b"com/sun/management/internal/OperatingSystemImpl", b"getFreeMemorySize0") => {
            Value::Long(os_memory().1 as i64)
        }
        (b"com/sun/management/internal/OperatingSystemImpl", b"getCommittedVirtualMemorySize0") => {
            Value::Long(os_memory().2 as i64)
        }
        (b"com/sun/management/internal/OperatingSystemImpl", b"getTotalSwapSpaceSize0") => {
            Value::Long(os_swap().0 as i64)
        }
        (b"com/sun/management/internal/OperatingSystemImpl", b"getFreeSwapSpaceSize0") => {
            Value::Long(os_swap().1 as i64)
        }
        (b"com/sun/management/internal/OperatingSystemImpl", b"getProcessCpuTime0") => {
            Value::Long(os_process_cpu_time_ns())
        }
        (b"com/sun/management/internal/OperatingSystemImpl", b"getProcessCpuLoad0") => {
            Value::Double(os_process_cpu_load())
        }
        (b"com/sun/management/internal/OperatingSystemImpl", b"getCpuLoad0") => {
            Value::Double(os_system_cpu_load())
        }

        // ---- com.sun.management.internal.Flag (writeableFlags) ----
        (b"com/sun/management/internal/Flag", b"getAllFlagNames") => {
            match flag_names_array(loader) {
                Ok(v) => v,
                Err(_) => Value::Null,
            }
        }
        (b"com/sun/management/internal/Flag", b"getInternalFlagCount") => {
            Value::Int(JvmFlag::all_flags().len() as i32)
        }
        (b"com/sun/management/internal/Flag", b"initialize") => Value::Null,
        (b"com/sun/management/internal/Flag", b"getFlags") => {
            match flag_get_flags(loader, arguments) {
                Ok(v) => v,
                Err(_) => Value::Int(0),
            }
        }
        (b"com/sun/management/internal/Flag", b"setLongValue")
        | (b"com/sun/management/internal/Flag", b"setDoubleValue")
        | (b"com/sun/management/internal/Flag", b"setBooleanValue")
        | (b"com/sun/management/internal/Flag", b"setStringValue") => {
            flag_set_value(loader, name, arguments);
            Value::Null
        }

        // ---- com.sun.management.internal.GarbageCollectorExtImpl ----
        // jmm_SetGCNotificationEnabled: records per-bean enable state.
        // (Actual notification delivery requires the GCTracer→JMX bridge;
        // the flag is stored so delivery can be wired when it lands.)
        (b"com/sun/management/internal/GarbageCollectorExtImpl", b"setNotificationEnabled") => {
            // instance native: [this, gc, enabled]
            let gc_handle = match arguments.get(1).copied().unwrap_or(Value::Null) {
                Value::Object(h) => h,
                _ => usize::MAX,
            };
            let enabled = matches!(arguments.get(2).copied().unwrap_or(Value::Int(0)), Value::Int(v) if v != 0)
                || matches!(arguments.get(2).copied().unwrap_or(Value::Null), Value::Long(v) if v != 0);
            if gc_handle != usize::MAX {
                crate::share::services::management::Management::global()
                    .set_gc_notification_enabled(gc_handle, enabled);
            }
            Value::Null
        }
        (b"com/sun/management/internal/DiagnosticCommandImpl", b"setNotificationEnabled") => {
            Value::Null
        }
        (b"com/sun/management/internal/DiagnosticCommandImpl", b"getDiagnosticCommands") => {
            crate::share::services::diagnosticCommand::ensure_registered();
            let names: Vec<String> =
                crate::share::services::diagnosticFramework::dcmd_list(
                    crate::share::services::diagnosticFramework::DCmdSource::MBean,
                )
                .into_iter()
                .map(|s| s.to_string())
                .collect();
            match host_string_array(loader, &names) {
                Ok(v) => v,
                Err(_) => Value::Null,
            }
        }
        (b"com/sun/management/internal/DiagnosticCommandImpl", b"getDiagnosticCommandInfo") => {
            match dcmd_info_array(loader, arguments) {
                Ok(v) => v,
                Err(_) => Value::Null,
            }
        }
        (b"com/sun/management/internal/DiagnosticCommandImpl", b"executeDiagnosticCommand") => {
            let cmd = string_arg(loader, arguments, 1).unwrap_or_default();
            let mut out: Vec<u8> = Vec::new();
            let _ = crate::share::services::diagnosticFramework::parse_and_execute(
                crate::share::services::diagnosticFramework::DCmdSource::MBean,
                &mut out,
                &cmd,
                ' ',
            );
            let text = String::from_utf8_lossy(&out).into_owned();
            Value::HostString(loader.storage.alloc_str(&text))
        }

        // ---- com.sun.management.internal.GcInfoBuilder ----
        // HotSpot exposes exactly one GC extension attribute on every
        // collector: GcThreadCount ('I'). See jmm_GetGCExtAttributeInfo /
        // jmm_GetLastGCStat in hotspot/share/services/management.cpp.
        (b"com/sun/management/internal/GcInfoBuilder", b"getNumGcExtAttributes") => {
            Value::Int(1)
        }
        (b"com/sun/management/internal/GcInfoBuilder", b"fillGcAttributeInfo") => {
            // instance native: [this, gc, num, names[], types[], descs[]]
            if let Some(Value::ObjectArray(h)) = arguments.get(3).copied() {
                let mut arrays = loader.obj_arrays.borrow_mut();
                if let Some(a) = arrays.get_mut(h) {
                    a.elements[0] = Value::HostString(loader.storage.alloc_str("GcThreadCount"));
                }
            }
            if let Some(Value::ObjectArray(h)) = arguments.get(5).copied() {
                let mut arrays = loader.obj_arrays.borrow_mut();
                if let Some(a) = arrays.get_mut(h) {
                    a.elements[0] = Value::HostString(loader.storage.alloc_str("Number of GC threads"));
                }
            }
            if let Some(Value::PrimitiveArray(h)) = arguments.get(4).copied() {
                let mut arrays = loader.arrays.borrow_mut();
                if let Some(crate::share::oops::typeArrayOop::TypeArrayOop::Char(v)) =
                    arrays.get_mut(h)
                {
                    if !v.is_empty() { v[0] = 'I' as u16; }
                }
            }
            Value::Null
        }
        (b"com/sun/management/internal/GcInfoBuilder", b"getLastGcInfo0") => {
            gc_last_info(loader, arguments, output, depth)?
        }

        // ---- com.sun.management.internal.HotSpotDiagnostic ----
        (b"com/sun/management/internal/HotSpotDiagnostic", b"dumpHeap0") => {
            let path = string_arg(loader, arguments, 1).unwrap_or_default();
            let dumper = crate::share::services::heapDumper::HeapDumper::with_gc_request(true);
            let _ = dumper.dump_to_file(&path);
            Value::Null
        }
        _ => return Ok(None),
    };
    let _ = (long_arg(arguments, 0), int_arg(arguments, 0));
    Ok(Some(result))
}

// ---- helpers for com.sun.management.internal ----

fn string_arg<'a>(loader: &ClassLoader<'a>, arguments: &[Value<'a>], i: usize) -> Option<String> {
    let v = arguments.get(i).copied().unwrap_or(Value::Null);
    super::stringNatives::string(loader, v).ok().flatten().map(|c| c.into_owned())
}

fn host_string_array<'a>(
    loader: &ClassLoader<'a>,
    names: &[String],
) -> io::Result<Value<'a>> {
    let mut array = ObjArrayOop::withComponent(names.len() as i32, b"java/lang/String")?;
    for (i, n) in names.iter().enumerate() {
        array.elements[i] = Value::HostString(loader.storage.alloc_str(n));
    }
    Ok(Value::ObjectArray(loader.alloc_obj_array(array)))
}

fn raw_instance<'a>(loader: &ClassLoader<'a>, class_name: &[u8]) -> io::Result<usize> {
    let klass = loader.load(class_name)?;
    let object = InstanceOop::new(klass)?;
    Ok(loader.alloc_object(object))
}

fn set_obj_field<'a>(
    loader: &ClassLoader<'a>,
    handle: usize,
    name: &[u8],
    desc: &[u8],
    value: Value<'a>,
) {
    let _ = super::nativeLookup::set_instance_field(loader, handle, name, desc, value);
}

fn set_bool_field<'a>(loader: &ClassLoader<'a>, handle: usize, name: &[u8], desc: &[u8], v: bool) {
    set_obj_field(loader, handle, name, desc, Value::Int(v as i32));
}

fn origin_enum_value<'a>(loader: &ClassLoader<'a>, origin: JvmFlagOrigin) -> Option<Value<'a>> {
    let name: &[u8] = match origin {
        JvmFlagOrigin::CommandLine => b"VM_CREATION",
        JvmFlagOrigin::Ergonometric => b"ERGONOMIC",
        JvmFlagOrigin::EnvironmentVariable => b"OTHER",
        JvmFlagOrigin::ConfigFile => b"CONFIG_FILE",
        JvmFlagOrigin::Api | JvmFlagOrigin::Management => b"MANAGEMENT",
        JvmFlagOrigin::AttachOnDemand => b"ATTACH_ON_DEMAND",
        JvmFlagOrigin::Other => b"OTHER",
    };
    let klass = loader.load(b"com/sun/management/VMOption$Origin").ok()?;
    for (i, info) in klass.static_field_infos.iter().enumerate() {
        if info.name == name {
            return klass.static_fields.get(i).map(|c| c.get());
        }
    }
    None
}

fn flag_names_array<'a>(loader: &ClassLoader<'a>) -> io::Result<Value<'a>> {
    let names: Vec<String> = JvmFlag::all_flags().iter().map(|f| f.name.to_string()).collect();
    host_string_array(loader, &names)
}

/// `Flag.getFlags(names, flags, count)` — allocates Flag objects and writes
/// them into the Flag[] argument. Returns number of elements written.
fn flag_get_flags<'a>(loader: &ClassLoader<'a>, arguments: &[Value<'a>]) -> io::Result<Value<'a>> {
    let names_v = arguments.get(0).copied().unwrap_or(Value::Null);
    let flags_h = match arguments.get(1).copied().unwrap_or(Value::Null) {
        Value::ObjectArray(h) => h,
        _ => return Ok(Value::Int(0)),
    };
    let count = int_arg(arguments, 2).max(0) as usize;

    let requested: Vec<String> = match names_v {
        Value::Null => JvmFlag::all_flags().iter().map(|f| f.name.to_string()).collect(),
        Value::ObjectArray(h) => {
            let arrays = loader.obj_arrays.borrow();
            match arrays.get(h) {
                Some(a) => a
                    .elements
                    .iter()
                    .filter_map(|e| match e {
                        Value::HostString(s) => Some((*s).to_string()),
                        Value::String(_) => string_arg(loader, std::slice::from_ref(e), 0),
                        _ => None,
                    })
                    .collect(),
                None => Vec::new(),
            }
        }
        _ => Vec::new(),
    };

    let mut written = 0usize;
    for (i, name) in requested.iter().enumerate().take(count) {
        let Some(flag) = JvmFlag::find_flag(name) else { continue };
        let handle = match raw_instance(loader, b"com/sun/management/internal/Flag") {
            Ok(h) => h,
            Err(_) => break,
        };
        set_obj_field(
            loader, handle, b"name", b"Ljava/lang/String;",
            Value::HostString(loader.storage.alloc_str(flag.name)),
        );
        // value: store the string form; VMOption does value.toString()
        set_obj_field(
            loader, handle, b"value", b"Ljava/lang/Object;",
            Value::HostString(loader.storage.alloc_str(&flag.value.as_str())),
        );
        set_bool_field(loader, handle, b"writeable", b"Z", flag.writeable);
        set_bool_field(loader, handle, b"external", b"Z", false);
        if let Some(origin) = origin_enum_value(loader, flag.origin) {
            set_obj_field(loader, handle, b"origin", b"Lcom/sun/management/VMOption$Origin;", origin);
        }
        {
            let mut arrays = loader.obj_arrays.borrow_mut();
            if let Some(a) = arrays.get_mut(flags_h) {
                if i < a.elements.len() {
                    a.elements[i] = Value::Object(handle);
                    written += 1;
                }
            }
        }
    }
    Ok(Value::Int(written as i32))
}

fn flag_set_value<'a>(loader: &ClassLoader<'a>, name: &[u8], arguments: &[Value<'a>]) {
    let flag_name = name.strip_suffix(b"Value").unwrap_or(name);
    let flag_name = std::str::from_utf8(flag_name).unwrap_or("");
    if flag_name.is_empty() { return; }
    let value = match name {
        b"setBooleanValue" => int_arg(arguments, 1) != 0,
        _ => true,
    };
    let _ = value;
    // Build "-XX:+/-flag=value" style string and delegate to set_flag.
    let raw = arguments.get(1).copied().unwrap_or(Value::Null);
    let text = match raw {
        Value::Long(v) => v.to_string(),
        Value::Int(v) => v.to_string(),
        Value::Double(v) => v.to_string(),
        _ => string_arg(loader, arguments, 1).unwrap_or_default(),
    };
    let (err, _msg) = WriteableFlags::set_flag(
        Some(flag_name),
        Some(&text),
        JvmFlagOrigin::Management,
    );
    let _ = err;
}

/// `DiagnosticCommandImpl.getDiagnosticCommandInfo(String[])` — builds
/// DiagnosticCommandInfo objects (arguments list left empty).
fn dcmd_info_array<'a>(
    loader: &ClassLoader<'a>,
    _arguments: &[Value<'a>],
) -> io::Result<Value<'a>> {
    crate::share::services::diagnosticCommand::ensure_registered();
    use crate::share::services::diagnosticFramework::{dcmd_info_list, DCmdSource};
    let infos = dcmd_info_list(DCmdSource::MBean);
    let mut elements = Vec::with_capacity(infos.len());
    for info in infos {
        let handle = raw_instance(loader, b"com/sun/management/internal/DiagnosticCommandInfo")?;
        set_obj_field(
            loader, handle, b"name", b"Ljava/lang/String;",
            Value::HostString(loader.storage.alloc_str(info.name)),
        );
        set_obj_field(
            loader, handle, b"description", b"Ljava/lang/String;",
            Value::HostString(loader.storage.alloc_str(info.description)),
        );
        set_obj_field(
            loader, handle, b"impact", b"Ljava/lang/String;",
            Value::HostString(loader.storage.alloc_str(info.impact)),
        );
        set_bool_field(loader, handle, b"enabled", b"Z", info.is_enabled);
        // arguments: empty ArrayList (size==0 → iteration safe)
        if let Ok(list) = raw_instance(loader, b"java/util/ArrayList") {
            set_obj_field(
                loader, handle, b"arguments",
                b"Ljava/util/List;", Value::Object(list),
            );
        }
        elements.push(Value::Object(handle));
    }
    let mut array = ObjArrayOop::withComponent(elements.len() as i32,
        b"com/sun/management/internal/DiagnosticCommandInfo")?;
    array.elements = elements;
    Ok(Value::ObjectArray(loader.alloc_obj_array(array)))
}

// ---- OperatingSystemImpl Win32 ----

#[cfg(windows)]
mod osstat {
    use std::sync::Mutex;

    #[repr(C)]
    pub struct MemoryStatusEx {
        pub dw_length: u32, pub dw_memory_load: u32,
        pub ull_total_phys: u64, pub ull_avail_phys: u64,
        pub ull_total_page_file: u64, pub ull_avail_page_file: u64,
        pub ull_total_virtual: u64, pub ull_avail_virtual: u64,
        pub ull_avail_extended_virtual: u64
    }

    unsafe extern "system" {
        fn GlobalMemoryStatusEx(buf: *mut MemoryStatusEx) -> i32;
        fn GetSystemTimes(idle: *mut u64, kernel: *mut u64, user: *mut u64) -> i32;
    }

    fn mem_status() -> MemoryStatusEx {
        unsafe {
            let mut m = MemoryStatusEx {
                dw_length: std::mem::size_of::<MemoryStatusEx>() as u32,
                dw_memory_load: 0, ull_total_phys: 0, ull_avail_phys: 0,
                ull_total_page_file: 0, ull_avail_page_file: 0,
                ull_total_virtual: 0, ull_avail_virtual: 0,
                ull_avail_extended_virtual: 0,
            };
            if GlobalMemoryStatusEx(&mut m) == 0 {
                return MemoryStatusEx {
                    dw_length: 0, dw_memory_load: 0, ull_total_phys: 0,
                    ull_avail_phys: 0, ull_total_page_file: 0,
                    ull_avail_page_file: 0, ull_total_virtual: 0,
                    ull_avail_virtual: 0, ull_avail_extended_virtual: 0,
                };
            }
            m
        }
    }

    pub fn memory() -> (u64, u64, u64) {
        let m = mem_status();
        (m.ull_total_phys, m.ull_avail_phys, m.ull_total_page_file)
    }

    pub fn swap() -> (u64, u64) {
        let m = mem_status();
        (
            m.ull_total_page_file.saturating_sub(m.ull_total_phys),
            m.ull_avail_page_file.saturating_sub(m.ull_avail_phys),
        )
    }

    pub fn process_cpu_time_ns() -> i64 {
        // platform::windows::process_vtime() — kernel+user seconds.
        (crate::share::platform::windows::OsWindows::process_vtime() * 1e9) as i64
    }

    static PREV_SYS: Mutex<Option<(u64, u64, u64)>> = Mutex::new(None);
    static PREV_PROC: Mutex<Option<(u64, std::time::Instant)>> = Mutex::new(None);

    fn system_times() -> Option<(u64, u64, u64)> {
        unsafe {
            let (mut i, mut k, mut u) = (0u64, 0u64, 0u64);
            if GetSystemTimes(&mut i, &mut k, &mut u) == 0 { return None; }
            Some((i, k, u))
        }
    }

    /// System CPU load since previous call, in [0,1]; first call returns 0.
    pub fn system_cpu_load() -> f64 {
        let now = match system_times() { Some(t) => t, None => return 0.0 };
        let mut g = PREV_SYS.lock().unwrap();
        let prev = *g;
        *g = Some(now);
        let Some((pi, pk, pu)) = prev else { return 0.0 };
        let idle = now.0.saturating_sub(pi);
        let total = (now.1 - pk).saturating_add(now.2 - pu);
        if total == 0 { 0.0 } else { (1.0 - idle as f64 / total as f64).clamp(0.0, 1.0) }
    }

    /// Process CPU load since previous call, in [0,1].
    pub fn process_cpu_load() -> f64 {
        let now = process_cpu_time_ns().max(0) as u64;
        let instant = std::time::Instant::now();
        let mut g = PREV_PROC.lock().unwrap();
        let prev = *g;
        *g = Some((now, instant));
        let Some((pi, pt)) = prev else { return 0.0 };
        let wall_ns = instant.duration_since(pt).as_nanos() as u64;
        if wall_ns == 0 { return 0.0; }
        (now.saturating_sub(pi) as f64 / wall_ns as f64).clamp(0.0, 1.0)
    }
}

#[cfg(windows)]
fn os_memory() -> (u64, u64, u64) { osstat::memory() }
#[cfg(windows)]
fn os_swap() -> (u64, u64) { osstat::swap() }
#[cfg(windows)]
fn os_process_cpu_time_ns() -> i64 { osstat::process_cpu_time_ns() }
#[cfg(windows)]
fn os_system_cpu_load() -> f64 { osstat::system_cpu_load() }
#[cfg(windows)]
fn os_process_cpu_load() -> f64 { osstat::process_cpu_load() }

#[cfg(not(windows))]
fn os_memory() -> (u64, u64, u64) { (0, 0, 0) }
#[cfg(not(windows))]
fn os_swap() -> (u64, u64) { (0, 0) }
#[cfg(not(windows))]
fn os_process_cpu_time_ns() -> i64 { 0 }
#[cfg(not(windows))]
fn os_system_cpu_load() -> f64 { 0.0 }
#[cfg(not(windows))]
fn os_process_cpu_load() -> f64 { 0.0 }

// ---------------- sun.tools.attach (Windows psapi/toolhelp port) ----------------

#[cfg(windows)]
mod attach {
    use std::ffi::c_void;
    use std::os::windows::ffi::OsStrExt;

    unsafe extern "system" {
        fn GetTempPathW(len: u32, buf: *mut u16) -> u32;
        fn GetVolumeInformationW(
            root: *const u16, vol_name: *mut u16, vol_name_size: u32,
            serial: *mut u32, max_component: *mut u32, flags: *mut u32,
            fs_name: *mut u16, fs_name_size: u32,
        ) -> i32;
        fn OpenProcess(access: u32, inherit: i32, pid: u32) -> *mut c_void;
        fn CloseHandle(h: *mut c_void) -> i32;
        fn EnumProcesses(pids: *mut u32, bytes: u32, returned: *mut u32) -> i32;
        fn EnumProcessModules(
            h: *mut c_void, modules: *mut *mut c_void, bytes: u32, returned: *mut u32,
        ) -> i32;
        fn GetModuleBaseNameA(
            h: *mut c_void, module: *mut c_void, name: *mut u8, size: u32,
        ) -> u32;
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    /// AttachProviderImpl.tempPath → GetTempPathW.
    pub fn temp_path() -> Option<String> {
        unsafe {
            let mut buf = vec![0u16; 256];
            let mut n = GetTempPathW(buf.len() as u32, buf.as_mut_ptr());
            if n == 0 { return None; }
            if n as usize > buf.len() {
                buf = vec![0u16; n as usize + 1];
                n = GetTempPathW(buf.len() as u32, buf.as_mut_ptr());
                if n == 0 { return None; }
            }
            let s = String::from_utf16_lossy(&buf[..(n as usize).saturating_sub(1)]);
            Some(s)
        }
    }

    /// AttachProviderImpl.volumeFlags → GetVolumeInformationW flags.
    pub fn volume_flags(volume: &str) -> u64 {
        unsafe {
            let root = wide(volume);
            let mut component = 0u32;
            let mut flags = 0u32;
            let ok = GetVolumeInformationW(
                root.as_ptr(), std::ptr::null_mut(), 0,
                std::ptr::null_mut(), &mut component, &mut flags,
                std::ptr::null_mut(), 0,
            );
            if ok != 0 { flags as u64 } else { 0 }
        }
    }

    /// AttachProviderImpl.enumProcesses → psapi EnumProcesses.
    pub fn enum_processes(max: i32) -> Vec<i32> {
        let max = max.max(0) as usize;
        if max == 0 { return Vec::new(); }
        unsafe {
            let mut pids = vec![0u32; max];
            let mut returned = 0u32;
            let ok = EnumProcesses(pids.as_mut_ptr(), (max * 4) as u32, &mut returned);
            if ok == 0 { return Vec::new(); }
            let n = (returned as usize / 4).min(max);
            pids[..n].iter().map(|&p| p as i32).collect()
        }
    }

    /// AttachProviderImpl.isLibraryLoadedByProcess → OpenProcess +
    /// EnumProcessModules + GetModuleBaseNameA.
    pub fn library_loaded(pid: i32, lib: &str) -> bool {
        unsafe {
            let h = OpenProcess(0x1000 | 0x0010, 0, pid as u32); // QUERY_INFORMATION|VM_READ
            if h.is_null() { return false; }
            let mut modules: Vec<*mut c_void> = vec![std::ptr::null_mut(); 1024];
            let mut returned = 0u32;
            let ok = EnumProcessModules(
                h, modules.as_mut_ptr(), (modules.len() * 8) as u32, &mut returned,
            );
            let mut found = false;
            if ok != 0 {
                let count = (returned as usize / 8).min(modules.len());
                let lib_b = lib.as_bytes();
                for &m in &modules[..count] {
                    let mut name = [0u8; 256];
                    let n = GetModuleBaseNameA(h, m, name.as_mut_ptr(), name.len() as u32);
                    if n == 0 { continue; }
                    let base = &name[..n as usize];
                    if base.eq_ignore_ascii_case(lib_b) { found = true; break; }
                }
            }
            CloseHandle(h);
            found
        }
    }
}

#[cfg(not(windows))]
mod attach {
    pub fn temp_path() -> Option<String> {
        std::env::temp_dir().to_str().map(|s| s.to_string())
    }
    pub fn volume_flags(_: &str) -> u64 { 0 }
    pub fn enum_processes(_: i32) -> Vec<i32> { Vec::new() }
    pub fn library_loaded(_: i32, _: &str) -> bool { false }
}

// ---------------------------------------------------------------------------
// GcInfoBuilder helpers (port of libmanagement_ext/GcInfoBuilder.c +
// hotspot jmm_GetLastGCStat semantics)
// ---------------------------------------------------------------------------

/// Creates a `java.lang.management.MemoryUsage` object (JJJJ ctor).
fn memory_usage_obj<'a>(
    loader: &ClassLoader<'a>,
    output: &mut dyn std::io::Write,
    depth: usize,
    init: i64,
    used: i64,
    committed: i64,
    max: i64,
) -> io::Result<usize> {
    use crate::share::interpreter::bytecodeInterpreter;
    use crate::share::runtime::javaCalls::{JavaCallArguments, JavaCalls};

    let klass = loader.load(b"java/lang/management/MemoryUsage")?;
    bytecodeInterpreter::initialize(loader, &klass, output, depth + 1)?;
    let handle = raw_instance(loader, b"java/lang/management/MemoryUsage")?;
    let value = Value::Object(handle);
    let mut call = JavaCallArguments::with_receiver(value);
    for amount in [init, used, committed, max] {
        call.push_long(amount);
    }
    JavaCalls::call_special(loader, &klass, b"<init>", b"(JJJJ)V", &call, output)?;
    Ok(handle)
}

/// Boxes an int into `java.lang.Integer`.
fn integer_obj<'a>(
    loader: &ClassLoader<'a>,
    output: &mut dyn std::io::Write,
    depth: usize,
    value: i32,
) -> io::Result<usize> {
    use crate::share::interpreter::bytecodeInterpreter;
    use crate::share::runtime::javaCalls::{JavaCallArguments, JavaCalls};

    let klass = loader.load(b"java/lang/Integer")?;
    bytecodeInterpreter::initialize(loader, &klass, output, depth + 1)?;
    let handle = raw_instance(loader, b"java/lang/Integer")?;
    let obj = Value::Object(handle);
    let mut call = JavaCallArguments::with_receiver(obj);
    call.push_int(value);
    JavaCalls::call_special(loader, &klass, b"<init>", b"(I)V", &call, output)?;
    Ok(handle)
}

/// Writes `handles[i]` into ObjectArray `arr` starting at `start`.
fn write_obj_array_elems<'a>(
    loader: &ClassLoader<'a>,
    arr: Value<'a>,
    start: usize,
    handles: &[usize],
) {
    if let Value::ObjectArray(h) = arr {
        let mut arrays = loader.obj_arrays.borrow_mut();
        if let Some(a) = arrays.get_mut(h) {
            for (i, &handle) in handles.iter().enumerate() {
                let idx = start + i;
                if idx < a.elements.len() {
                    a.elements[idx] = Value::Object(handle);
                }
            }
        }
    }
}

/// `GcInfoBuilder.getLastGcInfo0` — fills before/after MemoryUsage[] per
/// memory pool, ext attribute values, then constructs `GcInfo` via its
/// private constructor (mirrors JNU_NewObjectByName in GcInfoBuilder.c).
fn gc_last_info<'a>(
    loader: &ClassLoader<'a>,
    arguments: &[Value<'a>],
    output: &mut dyn std::io::Write,
    depth: usize,
) -> io::Result<Value<'a>> {
    use crate::share::interpreter::bytecodeInterpreter;
    use crate::share::runtime::javaCalls::{JavaCallArguments, JavaCalls};
    use crate::share::services::management::Management;

    // gc == NULL → JDK throws NPE; a null bean is a caller bug, return null.
    if matches!(arguments.get(1).copied().unwrap_or(Value::Null), Value::Null) {
        return Ok(Value::Null);
    }
    let mgmt = Management::global();
    // gc_index == 0 → no GC statistics available → return null (JDK semantics).
    let Some((index, start_ms, end_ms)) = mgmt.last_gc_stat() else {
        return Ok(Value::Null);
    };

    let pools = mgmt.memory_pools();
    let total = mgmt.total_heap_memory_usage();
    let before_val = arguments.get(5).copied().unwrap_or(Value::Null);
    let after_val = arguments.get(6).copied().unwrap_or(Value::Null);
    let ext_val = arguments.get(3).copied().unwrap_or(Value::Null);

    let arr_len = |v: Value<'a>| -> usize {
        if let Value::ObjectArray(h) = v {
            loader.obj_arrays.borrow().get(h).map(|a| a.elements.len()).unwrap_or(0)
        } else {
            0
        }
    };
    let n = arr_len(before_val).max(arr_len(after_val));

    // Per-pool usage: pool i → pools[i].usage; pools beyond the array are
    // ignored, missing pools fall back to total heap usage.
    let usage_for = |i: usize| -> (i64, i64, i64, i64) {
        let u = pools.get(i).map(|p| p.usage).unwrap_or(total);
        (u.init as i64, u.used as i64, u.committed as i64, u.max as i64)
    };

    // Before-GC usage
    let mut before_handles = Vec::with_capacity(n);
    for i in 0..n {
        let (a, b, c, d) = usage_for(i);
        before_handles.push(memory_usage_obj(loader, output, depth, a, b, c, d)?);
    }
    // After-GC usage: survivor-space rule — max==0 && used>0 → max=-1
    // (pools are swapped after GC; MemoryUsage::undefined_size).
    let mut after_handles = Vec::with_capacity(n);
    for i in 0..n {
        let (init, used, committed, max) = usage_for(i);
        let max = if max == 0 && used > 0 { -1 } else { max };
        after_handles.push(memory_usage_obj(loader, output, depth, init, used, committed, max)?);
    }
    write_obj_array_elems(loader, before_val, 0, &before_handles);
    write_obj_array_elems(loader, after_val, 0, &after_handles);

    // Extension attribute values: GcThreadCount ('I') at index 0.
    let gc_threads = std::thread::available_parallelism()
        .map(|p| p.get() as i32)
        .unwrap_or(1);
    let int_handle = integer_obj(loader, output, depth, gc_threads)?;
    write_obj_array_elems(loader, ext_val, 0, &[int_handle]);

    // Construct GcInfo via private ctor (JNU_NewObjectByName equivalent).
    let klass = loader.load(b"com/sun/management/GcInfo")?;
    bytecodeInterpreter::initialize(loader, &klass, output, depth + 1)?;
    let gcinfo = raw_instance(loader, b"com/sun/management/GcInfo")?;
    let receiver = Value::Object(gcinfo);
    let mut call = JavaCallArguments::with_receiver(receiver);
    call.push_oop(arguments.first().copied().unwrap_or(Value::Null)); // builder (this)
    call.push_long(index as i64);
    call.push_long(start_ms);
    call.push_long(end_ms);
    call.push_oop(before_val);
    call.push_oop(after_val);
    call.push_oop(ext_val);
    JavaCalls::call_special(
        loader,
        &klass,
        b"<init>",
        b"(Lcom/sun/management/internal/GcInfoBuilder;JJJ[Ljava/lang/management/MemoryUsage;[Ljava/lang/management/MemoryUsage;[Ljava/lang/Object;)V",
        &call,
        output,
    )?;
    Ok(receiver)
}
