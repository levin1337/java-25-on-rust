/* Port of OpenJDK 25 HotSpot opto/runtime (OptoRuntime) (share/opto/runtime.{hpp,cpp}) */
/// C2 runtime slow-path entry points (`OptoRuntime`).
pub struct OptoRuntime;
impl OptoRuntime {
    pub const NEW_INSTANCE_C: &'static str = "OptoRuntime::new_instance_C";
    pub const NEW_ARRAY_C: &'static str = "OptoRuntime::new_array_C";
    pub const MULTIANEWARRAY_C: &'static str = "OptoRuntime::multianewarray_C";
    pub const COMPLETE_MONITOR_LOCKING_C: &'static str = "OptoRuntime::complete_monitor_locking_C";
    pub const UNCOMMON_TRAP_BLOB: &'static str = "OptoRuntime::uncommon_trap_blob";
    pub const DEOPT_BLOB: &'static str = "OptoRuntime::deoptimization_blob";
}
