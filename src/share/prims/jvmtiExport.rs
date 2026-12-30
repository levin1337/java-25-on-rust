/*
 * Port of OpenJDK 25 HotSpot JvmtiExport
 * (share/prims/jvmtiExport.hpp / jvmtiExport.cpp)
 */

use std::sync::atomic::{AtomicBool, Ordering};

static POST_SINGLE_STEP: AtomicBool = AtomicBool::new(false);
static POST_METHOD_ENTRY: AtomicBool = AtomicBool::new(false);
static POST_METHOD_EXIT: AtomicBool = AtomicBool::new(false);
static POST_BREAKPOINT: AtomicBool = AtomicBool::new(false);
static POST_CLASS_FILE_LOAD_HOOK: AtomicBool = AtomicBool::new(false);

/// Port of HotSpot `JvmtiExport` VM-to-JVMTI event posting flags.
pub struct JvmtiExport;

impl JvmtiExport {
    pub fn should_post_single_step() -> bool {
        POST_SINGLE_STEP.load(Ordering::Relaxed)
    }
    pub fn set_should_post_single_step(v: bool) {
        POST_SINGLE_STEP.store(v, Ordering::Release);
    }
    pub fn should_post_method_entry() -> bool {
        POST_METHOD_ENTRY.load(Ordering::Relaxed)
    }
    pub fn set_should_post_method_entry(v: bool) {
        POST_METHOD_ENTRY.store(v, Ordering::Release);
    }
    pub fn should_post_method_exit() -> bool {
        POST_METHOD_EXIT.load(Ordering::Relaxed)
    }
    pub fn set_should_post_method_exit(v: bool) {
        POST_METHOD_EXIT.store(v, Ordering::Release);
    }
    pub fn should_post_breakpoint() -> bool {
        POST_BREAKPOINT.load(Ordering::Relaxed)
    }
    pub fn should_post_class_file_load_hook() -> bool {
        POST_CLASS_FILE_LOAD_HOOK.load(Ordering::Relaxed)
    }
}
