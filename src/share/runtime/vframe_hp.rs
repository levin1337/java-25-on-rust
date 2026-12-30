/*
 * Port of OpenJDK 25 HotSpot vframe_hp (share/runtime/vframe_hp.hpp / vframe_hp.cpp)
 *
 * High-precision compiled vframe operations: `CompiledVFrame` scope walking,
 * JVMTI deferred local variable updates (`JvmtiDeferredLocalVariableSet`),
 * and scalar-replaced object / eliminated monitor queries used by deoptimization.
 */

use super::handles::Handle;
use super::stackValue::{StackValue, StackValueType};
use super::stackValueCollection::StackValueCollection;
use super::vframe::CompiledVFrame;
use crate::share::oops::oop::Oop;

/// One deferred JVMTI local-variable update queued against a compiled frame
/// until it is deoptimized (`jvmtiDeferredLocalVariable`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JvmtiDeferredLocalVariable {
    pub index: usize,
    pub value_type: StackValueType,
    pub int_value: i64,
    pub oop_value: Oop,
}

impl JvmtiDeferredLocalVariable {
    pub fn new_int(index: usize, value: i32) -> Self {
        Self {
            index,
            value_type: StackValueType::Int,
            int_value: value as i64,
            oop_value: Oop::Null,
        }
    }

    pub fn new_object(index: usize, oop: Oop) -> Self {
        Self {
            index,
            value_type: StackValueType::Object,
            int_value: 0,
            oop_value: oop,
        }
    }

    pub fn to_stack_value(&self) -> StackValue {
        match self.value_type {
            StackValueType::Int => StackValue::from_jint(self.int_value as i32),
            StackValueType::Object => StackValue::from_handle(Handle::new(self.oop_value), false),
            StackValueType::Conflict => StackValue::conflict(),
        }
    }
}

/// Set of deferred JVMTI local updates bound to a specific compiled `(frame_id, vframe_id)`.
#[derive(Debug, Clone)]
pub struct JvmtiDeferredLocalVariableSet {
    pub frame_id: usize,
    pub vframe_id: usize,
    pub updates: Vec<JvmtiDeferredLocalVariable>,
}

impl JvmtiDeferredLocalVariableSet {
    pub fn new(frame_id: usize, vframe_id: usize) -> Self {
        Self {
            frame_id,
            vframe_id,
            updates: Vec::new(),
        }
    }

    pub fn matches(&self, frame_id: usize, vframe_id: usize) -> bool {
        self.frame_id == frame_id && self.vframe_id == vframe_id
    }

    pub fn set_value(&mut self, var: JvmtiDeferredLocalVariable) {
        if let Some(existing) = self.updates.iter_mut().find(|u| u.index == var.index) {
            *existing = var;
        } else {
            self.updates.push(var);
        }
    }

    /// Applies all queued updates to `locals` during deoptimization or JVMTI inspection.
    pub fn update_locals(&self, locals: &mut StackValueCollection) {
        for u in &self.updates {
            if u.index < locals.size() {
                *locals.at_mut(u.index) = u.to_stack_value();
            }
        }
    }
}

/// High-precision helpers on `CompiledVFrame` (mirrors `vframe_hp.cpp`).
pub struct CompiledVFrameHP;

impl CompiledVFrameHP {
    /// Returns the number of inlined virtual frames inside `cvf`'s physical frame.
    #[inline]
    pub fn inlined_depth(cvf: &CompiledVFrame) -> usize {
        cvf.scopes.len()
    }

    /// Returns true if any monitor in the current compiled scope was lock-elided
    /// by Escape Analysis (requires relocking during deoptimization).
    pub fn has_eliminated_monitors(cvf: &CompiledVFrame) -> bool {
        cvf.monitors().iter().any(|m| m.eliminated())
    }

    /// Returns true if any local or expression slot in the current compiled scope
    /// holds a scalar-replaced object (requires heap reallocation during deopt).
    pub fn has_scalar_replaced_objects(cvf: &CompiledVFrame) -> bool {
        let in_locals = cvf
            .locals()
            .map(|l| {
                l.as_slice()
                    .iter()
                    .any(|sv| sv.is_object() && sv.obj_is_scalar_replaced())
            })
            .unwrap_or(false);
        let in_exprs = cvf
            .expressions()
            .map(|e| {
                e.as_slice()
                    .iter()
                    .any(|sv| sv.is_object() && sv.obj_is_scalar_replaced())
            })
            .unwrap_or(false);
        in_locals || in_exprs
    }

    /// Applies a `JvmtiDeferredLocalVariableSet` onto `cvf`'s active scope locals.
    pub fn apply_deferred_locals(
        cvf: &mut CompiledVFrame,
        deferred: &JvmtiDeferredLocalVariableSet,
    ) {
        if let Some(scope) = cvf.current_scope_mut() {
            deferred.update_locals(&mut scope.locals);
        }
    }
}
