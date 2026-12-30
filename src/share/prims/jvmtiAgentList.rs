/*
 * Port of OpenJDK 25 HotSpot JvmtiAgentList
 * (share/prims/jvmtiAgentList.hpp / jvmtiAgentList.cpp)
 */

use super::jvmtiAgent::JvmtiAgent;
use std::sync::{Mutex, OnceLock};

static AGENT_LIST: OnceLock<Mutex<Vec<JvmtiAgent>>> = OnceLock::new();

fn list() -> &'static Mutex<Vec<JvmtiAgent>> {
    AGENT_LIST.get_or_init(|| Mutex::new(Vec::new()))
}

/// Port of HotSpot `JvmtiAgentList`.
pub struct JvmtiAgentList;

impl JvmtiAgentList {
    pub fn add(agent: JvmtiAgent) {
        list().lock().unwrap().push(agent);
    }

    pub fn count() -> usize {
        list().lock().unwrap().len()
    }

    pub fn snapshot() -> Vec<JvmtiAgent> {
        list().lock().unwrap().clone()
    }
}
