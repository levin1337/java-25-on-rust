/*
 * Port of OpenJDK 25 HotSpot MetaspaceTracer
 * (share/memory/metaspaceTracer.hpp / metaspaceTracer.cpp)
 *
 * Emits diagnostic/JFR events for Metaspace allocation failures, GC threshold
 * updates, and chunk free list summaries.
 */

use crate::share::memory::metaspaceChunkFreeListSummary::MetaspaceChunkFreeListSummary;
use crate::share::memory::metaspaceUtils::MetadataType;
use parking_lot::Mutex;
use std::sync::OnceLock;

/// Recorded Metaspace trace event.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MetaspaceTraceEvent {
    AllocationFailure {
        loader_name: String,
        hidden_class: bool,
        size_words: usize,
        mdtype: MetadataType,
    },
    GcThresholdChanged {
        old_value: usize,
        new_value: usize,
        updater: &'static str,
    },
    ChunkFreeListSummary {
        mdtype: MetadataType,
        summary: MetaspaceChunkFreeListSummary,
    },
}

/// Global Metaspace event tracer (HotSpot `MetaspaceTracer`).
pub struct MetaspaceTracer {
    events: Mutex<Vec<MetaspaceTraceEvent>>,
}

static TRACER: OnceLock<MetaspaceTracer> = OnceLock::new();

impl MetaspaceTracer {
    pub fn new() -> Self {
        Self {
            events: Mutex::new(Vec::new()),
        }
    }

    pub fn global() -> &'static Self {
        TRACER.get_or_init(Self::new)
    }

    pub fn report_metaspace_allocation_failure(
        &self,
        loader_name: &str,
        hidden_class: bool,
        size_words: usize,
        mdtype: MetadataType,
    ) {
        self.events
            .lock()
            .push(MetaspaceTraceEvent::AllocationFailure {
                loader_name: loader_name.to_string(),
                hidden_class,
                size_words,
                mdtype,
            });
    }

    pub fn report_gc_threshold(
        &self,
        old_value: usize,
        new_value: usize,
        updater: &'static str,
    ) {
        self.events
            .lock()
            .push(MetaspaceTraceEvent::GcThresholdChanged {
                old_value,
                new_value,
                updater,
            });
    }

    pub fn report_metaspace_chunk_free_list_summary(
        &self,
        mdtype: MetadataType,
        summary: MetaspaceChunkFreeListSummary,
    ) {
        self.events
            .lock()
            .push(MetaspaceTraceEvent::ChunkFreeListSummary { mdtype, summary });
    }

    pub fn snapshot_events(&self) -> Vec<MetaspaceTraceEvent> {
        self.events.lock().clone()
    }
}

impl Default for MetaspaceTracer {
    fn default() -> Self {
        Self::new()
    }
}
