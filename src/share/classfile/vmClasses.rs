/*
 * Port of OpenJDK 25 HotSpot vmClasses
 * (share/classfile/vmClasses.hpp / vmClasses.cpp)
 */

use super::vmClassID::VmClassID;
use super::vmClassMacros::vm_class_name;
use std::sync::atomic::{AtomicUsize, Ordering};

static KLASS_TABLE: [AtomicUsize; VmClassID::Limit as usize] =
    [const { AtomicUsize::new(0) }; VmClassID::Limit as usize];

/// Well-known bootstrap `InstanceKlass` registry (`vmClasses`).
pub struct VmClasses;

impl VmClasses {
    pub fn klass_at(id: VmClassID) -> usize {
        let idx = id as usize;
        if idx < KLASS_TABLE.len() {
            KLASS_TABLE[idx].load(Ordering::Acquire)
        } else {
            0
        }
    }

    pub fn set_klass_at(id: VmClassID, klass_ptr: usize) {
        let idx = id as usize;
        if idx < KLASS_TABLE.len() {
            KLASS_TABLE[idx].store(klass_ptr, Ordering::Release);
        }
    }

    pub fn name_for(id: VmClassID) -> &'static str {
        vm_class_name(id)
    }
}
