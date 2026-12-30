/*
 * Port of OpenJDK 25 HotSpot DebugInformationRecorder
 * (share/code/debugInfoRec.hpp / debugInfoRec.cpp)
 *
 * Records safepoint PcDescs, ScopeValues, MonitorValues, and OopMaps during compilation.
 */

use super::debugInfo::{MonitorValue, ScopeValue};
use super::oopRecorder::OopRecorder;

/// Recorded scope frame at a safepoint.
#[derive(Clone, Debug)]
pub struct RecordedScope {
    pub sender_offset: i32,
    pub method_index: i32,
    pub bci: i32,
    pub reexecute: bool,
    pub rethrow_exception: bool,
    pub return_oop: bool,
    pub locals: Vec<ScopeValue>,
    pub expressions: Vec<ScopeValue>,
    pub monitors: Vec<MonitorValue>,
}

/// Recorded PC -> scope/object-pool mapping (`PcDesc` entry inside `DebugInformationRecorder`).
#[derive(Clone, Debug)]
pub struct RecordedPcDesc {
    pub pc_offset: i32,
    pub scope_decode_offset: i32,
    pub obj_decode_offset: i32,
    pub is_method_handle_invoke: bool,
    pub return_oop: bool,
    pub reexecute: bool,
}

/// Port of HotSpot `DebugInformationRecorder`.
#[derive(Clone, Debug, Default)]
pub struct DebugInformationRecorder {
    oop_recorder: OopRecorder,
    pcs: Vec<RecordedPcDesc>,
    scopes: Vec<RecordedScope>,
    object_pools: Vec<Vec<ScopeValue>>,
    recording_non_safepoints: bool,
    last_scope_offset: i32,
}

impl DebugInformationRecorder {
    pub const SERIALIZED_NULL: i32 = 0;

    pub fn new(oop_recorder: OopRecorder) -> Self {
        Self {
            oop_recorder,
            pcs: Vec::new(),
            scopes: Vec::new(),
            object_pools: Vec::new(),
            recording_non_safepoints: false,
            last_scope_offset: Self::SERIALIZED_NULL,
        }
    }

    pub fn oop_recorder(&self) -> &OopRecorder {
        &self.oop_recorder
    }

    pub fn oop_recorder_mut(&mut self) -> &mut OopRecorder {
        &mut self.oop_recorder
    }

    pub fn add_safepoint(&mut self, pc_offset: i32) {
        self.last_scope_offset = Self::SERIALIZED_NULL;
        self.pcs.push(RecordedPcDesc {
            pc_offset,
            scope_decode_offset: Self::SERIALIZED_NULL,
            obj_decode_offset: Self::SERIALIZED_NULL,
            is_method_handle_invoke: false,
            return_oop: false,
            reexecute: false,
        });
    }

    pub fn describe_scope(
        &mut self,
        pc_offset: i32,
        method_index: i32,
        bci: i32,
        reexecute: bool,
        rethrow_exception: bool,
        return_oop: bool,
        locals: Vec<ScopeValue>,
        expressions: Vec<ScopeValue>,
        monitors: Vec<MonitorValue>,
    ) -> i32 {
        let scope_id = (self.scopes.len() + 1) as i32;
        self.scopes.push(RecordedScope {
            sender_offset: self.last_scope_offset,
            method_index,
            bci,
            reexecute,
            rethrow_exception,
            return_oop,
            locals,
            expressions,
            monitors,
        });
        self.last_scope_offset = scope_id;
        if let Some(last_pc) = self.pcs.iter_mut().rev().find(|p| p.pc_offset == pc_offset) {
            last_pc.scope_decode_offset = scope_id;
            last_pc.reexecute = reexecute;
            last_pc.return_oop = return_oop;
        }
        scope_id
    }

    pub fn dump_object_pool(&mut self, objects: Vec<ScopeValue>) -> i32 {
        let pool_id = (self.object_pools.len() + 1) as i32;
        self.object_pools.push(objects);
        if let Some(last_pc) = self.pcs.last_mut() {
            last_pc.obj_decode_offset = pool_id;
        }
        pool_id
    }

    pub fn end_safepoint(&mut self, _pc_offset: i32) {
        self.last_scope_offset = Self::SERIALIZED_NULL;
    }

    pub fn set_recording_non_safepoints(&mut self, enabled: bool) {
        self.recording_non_safepoints = enabled;
    }

    pub fn recording_non_safepoints(&self) -> bool {
        self.recording_non_safepoints
    }

    pub fn pcs(&self) -> &[RecordedPcDesc] {
        &self.pcs
    }

    pub fn scope_at(&self, offset: i32) -> Option<&RecordedScope> {
        if offset <= 0 {
            None
        } else {
            self.scopes.get((offset - 1) as usize)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_info_recorder_chains_inlined_scopes() {
        let mut rec = DebugInformationRecorder::new(OopRecorder::new());
        rec.add_safepoint(0x40);
        let outer = rec.describe_scope(0x40, 1, 10, false, false, false, vec![], vec![], vec![]);
        let inner = rec.describe_scope(0x40, 2, 4, true, false, false, vec![ScopeValue::ConstantInt(7)], vec![], vec![]);
        rec.end_safepoint(0x40);

        assert_eq!(rec.pcs().len(), 1);
        assert_eq!(rec.pcs()[0].scope_decode_offset, inner);
        assert_eq!(rec.scope_at(inner).unwrap().sender_offset, outer);
    }
}
