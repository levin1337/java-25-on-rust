/*
 * Port of OpenJDK 25 HotSpot JvmtiRawMonitor
 * (share/prims/jvmtiRawMonitor.hpp / jvmtiRawMonitor.cpp)
 */

use std::sync::{Condvar, Mutex};
use std::time::Duration;

struct RawMonitorState {
    owner_tid: Option<u64>,
    recursions: u32,
}

/// Reentrant JVMTI raw monitor supporting enter/exit/wait/notify/notifyAll (`JvmtiRawMonitor`).
pub struct JvmtiRawMonitor {
    name: String,
    state: Mutex<RawMonitorState>,
    cvar: Condvar,
}

impl JvmtiRawMonitor {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            state: Mutex::new(RawMonitorState {
                owner_tid: None,
                recursions: 0,
            }),
            cvar: Condvar::new(),
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn raw_enter(&self, tid: u64) {
        let mut st = self.state.lock().unwrap();
        loop {
            match st.owner_tid {
                None => {
                    st.owner_tid = Some(tid);
                    st.recursions = 1;
                    return;
                }
                Some(owner) if owner == tid => {
                    st.recursions += 1;
                    return;
                }
                Some(_) => {
                    st = self.cvar.wait(st).unwrap();
                }
            }
        }
    }

    pub fn raw_exit(&self, tid: u64) -> Result<(), &'static str> {
        let mut st = self.state.lock().unwrap();
        if st.owner_tid != Some(tid) {
            return Err("JVMTI_ERROR_NOT_MONITOR_OWNER");
        }
        st.recursions -= 1;
        if st.recursions == 0 {
            st.owner_tid = None;
            self.cvar.notify_one();
        }
        Ok(())
    }

    pub fn raw_wait(&self, tid: u64, millis: i64) -> Result<(), &'static str> {
        let mut st = self.state.lock().unwrap();
        if st.owner_tid != Some(tid) {
            return Err("JVMTI_ERROR_NOT_MONITOR_OWNER");
        }
        let saved = st.recursions;
        st.owner_tid = None;
        st.recursions = 0;
        self.cvar.notify_one();
        if millis <= 0 {
            st = self.cvar.wait(st).unwrap();
        } else {
            let (guard, _) = self
                .cvar
                .wait_timeout(st, Duration::from_millis(millis as u64))
                .unwrap();
            st = guard;
        }
        while st.owner_tid.is_some() {
            st = self.cvar.wait(st).unwrap();
        }
        st.owner_tid = Some(tid);
        st.recursions = saved;
        Ok(())
    }

    pub fn raw_notify(&self, tid: u64) -> Result<(), &'static str> {
        let st = self.state.lock().unwrap();
        if st.owner_tid != Some(tid) {
            return Err("JVMTI_ERROR_NOT_MONITOR_OWNER");
        }
        self.cvar.notify_one();
        Ok(())
    }

    pub fn raw_notify_all(&self, tid: u64) -> Result<(), &'static str> {
        let st = self.state.lock().unwrap();
        if st.owner_tid != Some(tid) {
            return Err("JVMTI_ERROR_NOT_MONITOR_OWNER");
        }
        self.cvar.notify_all();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jvmti_raw_monitor_reentrant_enter_exit() {
        let m = JvmtiRawMonitor::new("test_mon");
        m.raw_enter(1);
        m.raw_enter(1);
        assert!(m.raw_exit(2).is_err());
        assert!(m.raw_exit(1).is_ok());
        assert!(m.raw_exit(1).is_ok());
        assert!(m.raw_exit(1).is_err());
    }
}
