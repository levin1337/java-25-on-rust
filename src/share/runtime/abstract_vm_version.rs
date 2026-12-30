/*
 * Port of OpenJDK 25 HotSpot Abstract_VM_Version
 * (share/runtime/abstract_vm_version.hpp / abstract_vm_version.cpp)
 *
 * Provides VM name, version, release strings, CPU feature flags, and
 * internal version metadata for OpenJDK 25 on Rust.
 */

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

static VM_VERSION_INITIALIZED: AtomicBool = AtomicBool::new(false);
static CPU_FEATURES: AtomicU64 = AtomicU64::new(0);

pub struct Abstract_VM_Version;

impl Abstract_VM_Version {
    pub const JVM_VERSION_MAJOR: u32 = 25;
    pub const JVM_VERSION_MINOR: u32 = 0;
    pub const JVM_VERSION_SECURITY: u32 = 0;
    pub const JVM_VERSION_BUILD: u32 = 1;

    pub fn initialize() {
        let mut features: u64 = 0;
        #[cfg(target_arch = "x86_64")]
        {
            if std::is_x86_feature_detected!("sse2") {
                features |= 1 << 0;
            }
            if std::is_x86_feature_detected!("avx") {
                features |= 1 << 1;
            }
            if std::is_x86_feature_detected!("avx2") {
                features |= 1 << 2;
            }
            if std::is_x86_feature_detected!("bmi1") {
                features |= 1 << 3;
            }
            if std::is_x86_feature_detected!("bmi2") {
                features |= 1 << 4;
            }
            if std::is_x86_feature_detected!("popcnt") {
                features |= 1 << 5;
            }
        }
        CPU_FEATURES.store(features, Ordering::Release);
        VM_VERSION_INITIALIZED.store(true, Ordering::Release);
    }

    pub fn is_initialized() -> bool {
        VM_VERSION_INITIALIZED.load(Ordering::Acquire)
    }

    pub fn features() -> u64 {
        CPU_FEATURES.load(Ordering::Acquire)
    }

    pub fn vm_name() -> &'static str {
        "OpenJDK 64-Bit Server VM (Rust)"
    }

    pub fn vm_vendor() -> &'static str {
        "OpenJDK"
    }

    pub fn vm_info_string() -> &'static str {
        "mixed mode, sharing"
    }

    pub fn vm_release() -> &'static str {
        "25+1-rust"
    }

    pub fn vm_build_user() -> &'static str {
        "jvm25-rust"
    }

    pub fn jdk_debug_level() -> &'static str {
        if cfg!(debug_assertions) {
            "fastdebug"
        } else {
            "release"
        }
    }

    pub fn jre_release_version() -> &'static str {
        "25+1"
    }

    pub fn internal_vm_info_string() -> String {
        format!(
            "{} ({}) for {}-{} JRE ({})",
            Self::vm_name(),
            Self::vm_release(),
            std::env::consts::OS,
            std::env::consts::ARCH,
            Self::jre_release_version()
        )
    }

    pub fn supports_cx8() -> bool {
        true
    }

    pub fn supports_atomic_getset4() -> bool {
        true
    }

    pub fn supports_atomic_getset8() -> bool {
        true
    }

    pub fn supports_atomic_getadd4() -> bool {
        true
    }

    pub fn supports_atomic_getadd8() -> bool {
        true
    }

    pub fn page_size_count() -> usize {
        1
    }

    pub fn reserve_instruction_size() -> usize {
        64
    }
}
