/*
 * Port of OpenJDK 25 HotSpot ClassLoaderDataShared
 * (share/classfile/classLoaderDataShared.hpp / classLoaderDataShared.cpp)
 */

/// CDS archived module/package state per class loader (`ClassLoaderDataShared`).
#[derive(Clone, Debug, Default)]
pub struct ClassLoaderDataShared {
    pub archived_boot_modules: Vec<String>,
    pub archived_platform_modules: Vec<String>,
    pub archived_app_modules: Vec<String>,
}

impl ClassLoaderDataShared {
    pub fn new() -> Self {
        Self::default()
    }
}
