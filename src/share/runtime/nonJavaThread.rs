/*
 * Port of OpenJDK 25 HotSpot NonJavaThread / NamedThread / WatcherThread
 * (share/runtime/nonJavaThread.hpp / nonJavaThread.cpp)
 *
 * Base hierarchy for VM internal threads that do not execute Java bytecodes
 * (VMThread, GC threads, WatcherThread, StringDedupThread).
 */

use parking_lot::RwLock;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};

static NEXT_NJT_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Debug)]
pub struct NonJavaThread {
    id: u64,
    name: RwLock<String>,
    running: AtomicBool,
    is_watcher: bool,
    is_gc_thread: bool,
}

static NJT_LIST: OnceLock<RwLock<Vec<Arc<NonJavaThread>>>> = OnceLock::new();

impl NonJavaThread {
    pub fn new(name: impl Into<String>, is_watcher: bool, is_gc_thread: bool) -> Arc<Self> {
        let thread = Arc::new(Self {
            id: NEXT_NJT_ID.fetch_add(1, Ordering::Relaxed),
            name: RwLock::new(name.into()),
            running: AtomicBool::new(false),
            is_watcher,
            is_gc_thread,
        });
        Self::registry().write().push(Arc::clone(&thread));
        thread
    }

    fn registry() -> &'static RwLock<Vec<Arc<NonJavaThread>>> {
        NJT_LIST.get_or_init(|| RwLock::new(Vec::new()))
    }

    pub fn id(&self) -> u64 {
        self.id
    }

    pub fn name(&self) -> String {
        self.name.read().clone()
    }

    pub fn set_name(&self, name: impl Into<String>) {
        *self.name.write() = name.into();
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::Acquire)
    }

    pub fn set_running(&self, val: bool) {
        self.running.store(val, Ordering::Release);
    }

    pub fn is_watcher_thread(&self) -> bool {
        self.is_watcher
    }

    pub fn is_gc_thread(&self) -> bool {
        self.is_gc_thread
    }

    pub fn is_java_thread(&self) -> bool {
        false
    }

    /// Iterates over all registered `NonJavaThread` instances.
    pub fn all_threads() -> Vec<Arc<NonJavaThread>> {
        Self::registry().read().clone()
    }
}

/// Named internal thread (base for VMThread and GC worker threads).
pub struct NamedThread {
    inner: Arc<NonJavaThread>,
    gc_id: AtomicU64,
}

impl NamedThread {
    pub fn new(name: impl Into<String>, is_gc_thread: bool) -> Self {
        Self {
            inner: NonJavaThread::new(name, false, is_gc_thread),
            gc_id: AtomicU64::new(0),
        }
    }

    pub fn name(&self) -> String {
        self.inner.name()
    }

    pub fn set_name(&self, name: impl Into<String>) {
        self.inner.set_name(name);
    }

    pub fn gc_id(&self) -> u64 {
        self.gc_id.load(Ordering::Relaxed)
    }

    pub fn set_gc_id(&self, id: u64) {
        self.gc_id.store(id, Ordering::Relaxed);
    }

    pub fn as_non_java_thread(&self) -> &Arc<NonJavaThread> {
        &self.inner
    }
}

/// Singleton `WatcherThread` that drives `PeriodicTask` execution.
pub struct WatcherThread {
    inner: Arc<NonJavaThread>,
    should_terminate: AtomicBool,
}

static WATCHER_THREAD: OnceLock<WatcherThread> = OnceLock::new();

impl WatcherThread {
    pub fn global() -> &'static Self {
        WATCHER_THREAD.get_or_init(|| Self {
            inner: NonJavaThread::new("VM Periodic Task Thread", true, false),
            should_terminate: AtomicBool::new(false),
        })
    }

    pub fn start() {
        let w = Self::global();
        w.should_terminate.store(false, Ordering::Release);
        w.inner.set_running(true);
    }

    pub fn stop() {
        let w = Self::global();
        w.should_terminate.store(true, Ordering::Release);
        w.inner.set_running(false);
    }

    pub fn should_terminate(&self) -> bool {
        self.should_terminate.load(Ordering::Acquire)
    }
}
