/*
 * Port of OpenJDK 25 HotSpot continuationJavaClasses
 * (share/runtime/continuationJavaClasses.hpp / continuationJavaClasses.cpp)
 *
 * Field-offset descriptors and accessors for JDK internal Loom classes:
 * `jdk.internal.vm.Continuation`, `jdk.internal.vm.ContinuationScope`, and
 * `jdk.internal.vm.StackChunk`.
 */

use std::sync::atomic::{AtomicI32, Ordering};

static SCOPE_NAME_OFFSET: AtomicI32 = AtomicI32::new(16);

static CONT_SCOPE_OFFSET: AtomicI32 = AtomicI32::new(16);
static CONT_TARGET_OFFSET: AtomicI32 = AtomicI32::new(24);
static CONT_PARENT_OFFSET: AtomicI32 = AtomicI32::new(32);
static CONT_YIELD_INFO_OFFSET: AtomicI32 = AtomicI32::new(40);
static CONT_TAIL_OFFSET: AtomicI32 = AtomicI32::new(48);
static CONT_MOUNTED_OFFSET: AtomicI32 = AtomicI32::new(56);
static CONT_DONE_OFFSET: AtomicI32 = AtomicI32::new(57);
static CONT_PREEMPTED_OFFSET: AtomicI32 = AtomicI32::new(58);

static CHUNK_PARENT_OFFSET: AtomicI32 = AtomicI32::new(16);
static CHUNK_SIZE_OFFSET: AtomicI32 = AtomicI32::new(24);
static CHUNK_SP_OFFSET: AtomicI32 = AtomicI32::new(28);
static CHUNK_PC_OFFSET: AtomicI32 = AtomicI32::new(32);
static CHUNK_ARGSIZE_OFFSET: AtomicI32 = AtomicI32::new(40);
static CHUNK_FLAGS_OFFSET: AtomicI32 = AtomicI32::new(44);
static CHUNK_MAX_THAWING_SIZE_OFFSET: AtomicI32 = AtomicI32::new(48);
static CHUNK_LOCKSTACK_SIZE_OFFSET: AtomicI32 = AtomicI32::new(52);
static CHUNK_CONT_OFFSET: AtomicI32 = AtomicI32::new(56);

/// Field offset table for `jdk.internal.vm.ContinuationScope`.
pub struct JdkInternalVmContinuationScope;

impl JdkInternalVmContinuationScope {
    pub const CLASS_NAME: &'static str = "jdk/internal/vm/ContinuationScope";

    #[inline]
    pub fn name_offset() -> i32 {
        SCOPE_NAME_OFFSET.load(Ordering::Relaxed)
    }

    #[inline]
    pub fn set_name_offset(offset: i32) {
        SCOPE_NAME_OFFSET.store(offset, Ordering::Relaxed);
    }
}

/// Field offset table for `jdk.internal.vm.Continuation`.
pub struct JdkInternalVmContinuation;

impl JdkInternalVmContinuation {
    pub const CLASS_NAME: &'static str = "jdk/internal/vm/Continuation";

    #[inline]
    pub fn scope_offset() -> i32 {
        CONT_SCOPE_OFFSET.load(Ordering::Relaxed)
    }
    #[inline]
    pub fn target_offset() -> i32 {
        CONT_TARGET_OFFSET.load(Ordering::Relaxed)
    }
    #[inline]
    pub fn parent_offset() -> i32 {
        CONT_PARENT_OFFSET.load(Ordering::Relaxed)
    }
    #[inline]
    pub fn yield_info_offset() -> i32 {
        CONT_YIELD_INFO_OFFSET.load(Ordering::Relaxed)
    }
    #[inline]
    pub fn tail_offset() -> i32 {
        CONT_TAIL_OFFSET.load(Ordering::Relaxed)
    }
    #[inline]
    pub fn mounted_offset() -> i32 {
        CONT_MOUNTED_OFFSET.load(Ordering::Relaxed)
    }
    #[inline]
    pub fn done_offset() -> i32 {
        CONT_DONE_OFFSET.load(Ordering::Relaxed)
    }
    #[inline]
    pub fn preempted_offset() -> i32 {
        CONT_PREEMPTED_OFFSET.load(Ordering::Relaxed)
    }

    pub fn compute_offsets() {
        CONT_SCOPE_OFFSET.store(16, Ordering::Relaxed);
        CONT_TARGET_OFFSET.store(24, Ordering::Relaxed);
        CONT_PARENT_OFFSET.store(32, Ordering::Relaxed);
        CONT_YIELD_INFO_OFFSET.store(40, Ordering::Relaxed);
        CONT_TAIL_OFFSET.store(48, Ordering::Relaxed);
        CONT_MOUNTED_OFFSET.store(56, Ordering::Relaxed);
        CONT_DONE_OFFSET.store(57, Ordering::Relaxed);
        CONT_PREEMPTED_OFFSET.store(58, Ordering::Relaxed);
    }
}

/// Field offset table for `jdk.internal.vm.StackChunk`.
pub struct JdkInternalVmStackChunk;

impl JdkInternalVmStackChunk {
    pub const CLASS_NAME: &'static str = "jdk/internal/vm/StackChunk";

    #[inline]
    pub fn parent_offset() -> i32 {
        CHUNK_PARENT_OFFSET.load(Ordering::Relaxed)
    }
    #[inline]
    pub fn size_offset() -> i32 {
        CHUNK_SIZE_OFFSET.load(Ordering::Relaxed)
    }
    #[inline]
    pub fn sp_offset() -> i32 {
        CHUNK_SP_OFFSET.load(Ordering::Relaxed)
    }
    #[inline]
    pub fn pc_offset() -> i32 {
        CHUNK_PC_OFFSET.load(Ordering::Relaxed)
    }
    #[inline]
    pub fn argsize_offset() -> i32 {
        CHUNK_ARGSIZE_OFFSET.load(Ordering::Relaxed)
    }
    #[inline]
    pub fn flags_offset() -> i32 {
        CHUNK_FLAGS_OFFSET.load(Ordering::Relaxed)
    }
    #[inline]
    pub fn max_thawing_size_offset() -> i32 {
        CHUNK_MAX_THAWING_SIZE_OFFSET.load(Ordering::Relaxed)
    }
    #[inline]
    pub fn lockstack_size_offset() -> i32 {
        CHUNK_LOCKSTACK_SIZE_OFFSET.load(Ordering::Relaxed)
    }
    #[inline]
    pub fn cont_offset() -> i32 {
        CHUNK_CONT_OFFSET.load(Ordering::Relaxed)
    }

    pub fn compute_offsets() {
        CHUNK_PARENT_OFFSET.store(16, Ordering::Relaxed);
        CHUNK_SIZE_OFFSET.store(24, Ordering::Relaxed);
        CHUNK_SP_OFFSET.store(28, Ordering::Relaxed);
        CHUNK_PC_OFFSET.store(32, Ordering::Relaxed);
        CHUNK_ARGSIZE_OFFSET.store(40, Ordering::Relaxed);
        CHUNK_FLAGS_OFFSET.store(44, Ordering::Relaxed);
        CHUNK_MAX_THAWING_SIZE_OFFSET.store(48, Ordering::Relaxed);
        CHUNK_LOCKSTACK_SIZE_OFFSET.store(52, Ordering::Relaxed);
        CHUNK_CONT_OFFSET.store(56, Ordering::Relaxed);
    }
}
