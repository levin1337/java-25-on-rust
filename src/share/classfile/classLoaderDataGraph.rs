/*
 * Port of OpenJDK 25 HotSpot ClassLoaderDataGraph
 * (share/classfile/classLoaderDataGraph.hpp / classLoaderDataGraph.cpp)
 */

use super::classLoaderData::ClassLoaderData;
use std::sync::{Mutex, OnceLock};

static CLD_GRAPH: OnceLock<Mutex<Vec<ClassLoaderData>>> = OnceLock::new();

fn graph() -> &'static Mutex<Vec<ClassLoaderData>> {
    CLD_GRAPH.get_or_init(|| Mutex::new(vec![ClassLoaderData::new("bootstrap", true, false)]))
}

/// Global graph of all live `ClassLoaderData` instances (`ClassLoaderDataGraph`).
pub struct ClassLoaderDataGraph;

impl ClassLoaderDataGraph {
    pub fn add(cld: ClassLoaderData) -> usize {
        let mut g = graph().lock().unwrap();
        let idx = g.len();
        g.push(cld);
        idx
    }

    pub fn count() -> usize {
        graph().lock().unwrap().len()
    }

    pub fn purge_unloading() -> usize {
        let mut g = graph().lock().unwrap();
        let before = g.len();
        g.retain(|c| c.is_boot || !c.is_unloading());
        before - g.len()
    }
}
