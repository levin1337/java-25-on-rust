/*
 * Port of OpenJDK 25 HotSpot VM_Version (share/runtime/vm_version.hpp / vm_version.cpp)
 *
 * Concrete architecture-aware `VM_Version` built atop `Abstract_VM_Version`.
 */

pub use super::abstract_vm_version::Abstract_VM_Version;

pub struct VM_Version;

impl VM_Version {
    pub fn initialize() {
        Abstract_VM_Version::initialize();
    }

    pub fn is_initialized() -> bool {
        Abstract_VM_Version::is_initialized()
    }

    pub fn cpu_features() -> u64 {
        Abstract_VM_Version::features()
    }

    pub fn vm_name() -> &'static str {
        Abstract_VM_Version::vm_name()
    }

    pub fn vm_release() -> &'static str {
        Abstract_VM_Version::vm_release()
    }

    pub fn internal_vm_info_string() -> String {
        Abstract_VM_Version::internal_vm_info_string()
    }

    pub fn supports_fast_class_init_checks() -> bool {
        true
    }

    pub fn supports_stack_watermark_barrier() -> bool {
        true
    }

    pub fn supports_recursive_lightweight_locking() -> bool {
        true
    }
}
