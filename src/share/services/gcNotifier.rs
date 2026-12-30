/*
 * Port of OpenJDK 25 HotSpot GCNotifier
 * (share/services/gcNotifier.hpp / gcNotifier.cpp)
 */

use super::memoryManager::GCStatInfo;
use std::collections::VecDeque;
use std::sync::{Mutex, OnceLock};

/// Queued GC notification request delivered to JMX listeners on the NotificationThread.
#[derive(Clone, Debug)]
pub struct GCNotificationRequest {
    pub timestamp: i64,
    pub gc_manager_name: String,
    pub gc_action: String,
    pub gc_cause: String,
    pub gc_stat_info: GCStatInfo,
}

static REQUEST_QUEUE: OnceLock<Mutex<VecDeque<GCNotificationRequest>>> = OnceLock::new();

fn queue() -> &'static Mutex<VecDeque<GCNotificationRequest>> {
    REQUEST_QUEUE.get_or_init(|| Mutex::new(VecDeque::new()))
}

/// Port of HotSpot `GCNotifier`.
pub struct GCNotifier;

impl GCNotifier {
    pub fn push_notification(
        gc_manager_name: impl Into<String>,
        gc_action: impl Into<String>,
        gc_cause: impl Into<String>,
        timestamp: i64,
        gc_stat_info: GCStatInfo,
    ) {
        let req = GCNotificationRequest {
            timestamp,
            gc_manager_name: gc_manager_name.into(),
            gc_action: gc_action.into(),
            gc_cause: gc_cause.into(),
            gc_stat_info,
        };
        queue().lock().unwrap().push_back(req);
    }

    pub fn has_event() -> bool {
        !queue().lock().unwrap().is_empty()
    }

    pub fn pop_notification() -> Option<GCNotificationRequest> {
        queue().lock().unwrap().pop_front()
    }

    pub fn pending_count() -> usize {
        queue().lock().unwrap().len()
    }
}
