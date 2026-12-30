/*
 * Port of OpenJDK 25 HotSpot NotificationThread
 * (share/runtime/notificationThread.hpp / notificationThread.cpp)
 *
 * Hidden JavaThread responsible for delivering asynchronous JMX memory
 * threshold, GC notification, and diagnostic command notifications.
 */

use parking_lot::Mutex;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

#[derive(Debug, Clone)]
pub struct PendingNotification {
    pub source: String,
    pub message: String,
    pub timestamp_ms: u64,
}

pub struct NotificationThread {
    running: AtomicBool,
    pending: Mutex<VecDeque<PendingNotification>>,
}

static NOTIFICATION_THREAD: OnceLock<NotificationThread> = OnceLock::new();

impl NotificationThread {
    pub fn new() -> Self {
        Self {
            running: AtomicBool::new(false),
            pending: Mutex::new(VecDeque::new()),
        }
    }

    pub fn global() -> &'static Self {
        NOTIFICATION_THREAD.get_or_init(Self::new)
    }

    pub fn initialize() {
        Self::global().running.store(true, Ordering::Release);
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::Acquire)
    }

    pub fn is_hidden_from_external_view(&self) -> bool {
        true
    }

    pub fn enqueue(&self, notification: PendingNotification) {
        self.pending.lock().push_back(notification);
    }

    pub fn has_pending_work(&self) -> bool {
        !self.pending.lock().is_empty()
    }

    pub fn drain_pending(&self) -> Vec<PendingNotification> {
        self.pending.lock().drain(..).collect()
    }
}

impl Default for NotificationThread {
    fn default() -> Self {
        Self::new()
    }
}
