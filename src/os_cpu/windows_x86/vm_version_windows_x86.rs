//! Port of OpenJDK 25 HotSpot `os_cpu/windows_x86/vm_version_windows_x86.cpp`
//! and x86_64 `VM_Version` CPUID feature detection.
//!
//! Executes real x86_64 `CPUID` instructions to detect CPU vendor, family/model/stepping,
//! ISA feature flags (SSE..AVX-512, BMI, AES, SHA, POPCNT, SERIALIZE, RDTSCP), and
//! L1 cache line size.

use std::sync::OnceLock;

/// Detected x86_64 CPUID features and cache geometry.
#[derive(Debug, Clone)]
pub struct CpuInfo {
    pub vendor: String,
    pub max_leaf: u32,
    pub max_ext_leaf: u32,
    pub family: u32,
    pub model: u32,
    pub stepping: u32,
    pub l1_line_size: usize,
    pub features_ecx_1: u32,
    pub features_edx_1: u32,
    pub features_ebx_7: u32,
    pub features_ecx_7: u32,
    pub features_edx_7: u32,
    pub ext_features_ecx: u32,
    pub ext_features_edx: u32,
}

static CPU_INFO: OnceLock<CpuInfo> = OnceLock::new();

/// Port of HotSpot `VM_Version` for Windows x86_64.
pub struct VM_Version;

impl VM_Version {
    /// Detect and cache CPUID info.
    pub fn info() -> &'static CpuInfo {
        CPU_INFO.get_or_init(detect_cpu_info)
    }

    /// Initialize CPU feature detection (idempotent).
    pub fn initialize() {
        let _ = Self::info();
    }

    /// L1 data cache line size in bytes (typically 64 on x86_64).
    #[inline]
    pub fn L1_line_size() -> usize {
        Self::info().l1_line_size
    }

    #[inline]
    pub fn supports_sse() -> bool {
        (Self::info().features_edx_1 & (1 << 25)) != 0
    }

    #[inline]
    pub fn supports_sse2() -> bool {
        (Self::info().features_edx_1 & (1 << 26)) != 0
    }

    #[inline]
    pub fn supports_sse3() -> bool {
        (Self::info().features_ecx_1 & (1 << 0)) != 0
    }

    #[inline]
    pub fn supports_clmul() -> bool {
        (Self::info().features_ecx_1 & (1 << 1)) != 0
    }

    #[inline]
    pub fn supports_ssse3() -> bool {
        (Self::info().features_ecx_1 & (1 << 9)) != 0
    }

    #[inline]
    pub fn supports_fma() -> bool {
        (Self::info().features_ecx_1 & (1 << 12)) != 0
    }

    #[inline]
    pub fn supports_cmpxchg16b() -> bool {
        (Self::info().features_ecx_1 & (1 << 13)) != 0
    }

    #[inline]
    pub fn supports_sse4_1() -> bool {
        (Self::info().features_ecx_1 & (1 << 19)) != 0
    }

    #[inline]
    pub fn supports_sse4_2() -> bool {
        (Self::info().features_ecx_1 & (1 << 20)) != 0
    }

    #[inline]
    pub fn supports_popcnt() -> bool {
        (Self::info().features_ecx_1 & (1 << 23)) != 0
    }

    #[inline]
    pub fn supports_aes() -> bool {
        (Self::info().features_ecx_1 & (1 << 25)) != 0
    }

    #[inline]
    pub fn supports_avx() -> bool {
        (Self::info().features_ecx_1 & (1 << 28)) != 0
    }

    #[inline]
    pub fn supports_bmi1() -> bool {
        (Self::info().features_ebx_7 & (1 << 3)) != 0
    }

    #[inline]
    pub fn supports_avx2() -> bool {
        (Self::info().features_ebx_7 & (1 << 5)) != 0
    }

    #[inline]
    pub fn supports_bmi2() -> bool {
        (Self::info().features_ebx_7 & (1 << 8)) != 0
    }

    #[inline]
    pub fn supports_avx512f() -> bool {
        (Self::info().features_ebx_7 & (1 << 16)) != 0
    }

    #[inline]
    pub fn supports_sha() -> bool {
        (Self::info().features_ebx_7 & (1 << 29)) != 0
    }

    /// Mirrors `VM_Version::supports_serialize()` used by `OrderAccess::cross_modify_fence_impl`.
    #[inline]
    pub fn supports_serialize() -> bool {
        (Self::info().features_edx_7 & (1 << 14)) != 0
    }

    #[inline]
    pub fn supports_rdtscp() -> bool {
        (Self::info().ext_features_edx & (1 << 27)) != 0
    }

    #[inline]
    pub fn is_intel() -> bool {
        Self::info().vendor == "GenuineIntel"
    }

    #[inline]
    pub fn is_amd() -> bool {
        Self::info().vendor == "AuthenticAMD"
    }

    pub fn cpu_features_string() -> String {
        let mut feats = Vec::new();
        if Self::supports_sse() {
            feats.push("sse");
        }
        if Self::supports_sse2() {
            feats.push("sse2");
        }
        if Self::supports_sse3() {
            feats.push("sse3");
        }
        if Self::supports_ssse3() {
            feats.push("ssse3");
        }
        if Self::supports_sse4_1() {
            feats.push("sse4.1");
        }
        if Self::supports_sse4_2() {
            feats.push("sse4.2");
        }
        if Self::supports_popcnt() {
            feats.push("popcnt");
        }
        if Self::supports_aes() {
            feats.push("aes");
        }
        if Self::supports_clmul() {
            feats.push("clmul");
        }
        if Self::supports_avx() {
            feats.push("avx");
        }
        if Self::supports_avx2() {
            feats.push("avx2");
        }
        if Self::supports_fma() {
            feats.push("fma");
        }
        if Self::supports_bmi1() {
            feats.push("bmi1");
        }
        if Self::supports_bmi2() {
            feats.push("bmi2");
        }
        if Self::supports_avx512f() {
            feats.push("avx512f");
        }
        if Self::supports_sha() {
            feats.push("sha");
        }
        if Self::supports_serialize() {
            feats.push("serialize");
        }
        if Self::supports_rdtscp() {
            feats.push("rdtscp");
        }
        feats.join(", ")
    }
}

#[cfg(target_arch = "x86_64")]
fn detect_cpu_info() -> CpuInfo {
    #[allow(unused_unsafe)]
    let leaf0 = unsafe { core::arch::x86_64::__cpuid(0) };
    let max_leaf = leaf0.eax;

    let mut vendor_bytes = [0u8; 12];
    vendor_bytes[0..4].copy_from_slice(&leaf0.ebx.to_le_bytes());
    vendor_bytes[4..8].copy_from_slice(&leaf0.edx.to_le_bytes());
    vendor_bytes[8..12].copy_from_slice(&leaf0.ecx.to_le_bytes());
    let vendor = String::from_utf8_lossy(&vendor_bytes).into_owned();

    let mut family = 0u32;
    let mut model = 0u32;
    let mut stepping = 0u32;
    let mut l1_line_size = 64usize;
    let mut features_ecx_1 = 0u32;
    let mut features_edx_1 = 0u32;

    if max_leaf >= 1 {
        #[allow(unused_unsafe)]
        let leaf1 = unsafe { core::arch::x86_64::__cpuid(1) };
        stepping = leaf1.eax & 0xF;
        let base_model = (leaf1.eax >> 4) & 0xF;
        let base_family = (leaf1.eax >> 8) & 0xF;
        let ext_model = (leaf1.eax >> 16) & 0xF;
        let ext_family = (leaf1.eax >> 20) & 0xFF;

        family = if base_family == 0xF {
            base_family + ext_family
        } else {
            base_family
        };
        model = if base_family == 6 || base_family == 0xF {
            (ext_model << 4) | base_model
        } else {
            base_model
        };

        let clflush = ((leaf1.ebx >> 8) & 0xFF) as usize * 8;
        if clflush >= 32 {
            l1_line_size = clflush;
        }
        features_ecx_1 = leaf1.ecx;
        features_edx_1 = leaf1.edx;
    }

    let mut features_ebx_7 = 0u32;
    let mut features_ecx_7 = 0u32;
    let mut features_edx_7 = 0u32;
    if max_leaf >= 7 {
        #[allow(unused_unsafe)]
        let leaf7 = unsafe { core::arch::x86_64::__cpuid_count(7, 0) };
        features_ebx_7 = leaf7.ebx;
        features_ecx_7 = leaf7.ecx;
        features_edx_7 = leaf7.edx;
    }

    #[allow(unused_unsafe)]
    let ext0 = unsafe { core::arch::x86_64::__cpuid(0x8000_0000) };
    let max_ext_leaf = ext0.eax;
    let mut ext_features_ecx = 0u32;
    let mut ext_features_edx = 0u32;
    if max_ext_leaf >= 0x8000_0001 {
        #[allow(unused_unsafe)]
        let ext1 = unsafe { core::arch::x86_64::__cpuid(0x8000_0001) };
        ext_features_ecx = ext1.ecx;
        ext_features_edx = ext1.edx;
    }

    CpuInfo {
        vendor,
        max_leaf,
        max_ext_leaf,
        family,
        model,
        stepping,
        l1_line_size,
        features_ecx_1,
        features_edx_1,
        features_ebx_7,
        features_ecx_7,
        features_edx_7,
        ext_features_ecx,
        ext_features_edx,
    }
}

#[cfg(not(target_arch = "x86_64"))]
fn detect_cpu_info() -> CpuInfo {
    CpuInfo {
        vendor: "Unknown".to_string(),
        max_leaf: 0,
        max_ext_leaf: 0,
        family: 0,
        model: 0,
        stepping: 0,
        l1_line_size: 64,
        features_ecx_1: 0,
        features_edx_1: 0,
        features_ebx_7: 0,
        features_ecx_7: 0,
        features_edx_7: 0,
        ext_features_ecx: 0,
        ext_features_edx: 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cpuid_detection() {
        VM_Version::initialize();
        let info = VM_Version::info();
        assert!(!info.vendor.is_empty());
        assert!(VM_Version::L1_line_size() >= 32);
        #[cfg(target_arch = "x86_64")]
        {
            // SSE and SSE2 are architecturally mandatory on x86_64
            assert!(VM_Version::supports_sse());
            assert!(VM_Version::supports_sse2());
        }
    }
}
