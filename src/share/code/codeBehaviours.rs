/*
 * Port of OpenJDK 25 HotSpot CodeBehaviours
 * (share/code/codeBehaviours.hpp / codeBehaviours.cpp)
 */

/// Pluggable IC locking behaviour (`CompiledICProtectionBehaviour`).
pub trait CompiledICProtectionBehaviour: Send + Sync {
    fn lock(&self, nmethod_id: usize) -> bool;
    fn unlock(&self, nmethod_id: usize);
    fn is_safe(&self, nmethod_id: usize) -> bool;
}

/// Default HotSpot `DefaultICProtectionBehaviour`.
pub struct DefaultICProtectionBehaviour;

impl CompiledICProtectionBehaviour for DefaultICProtectionBehaviour {
    fn lock(&self, _nmethod_id: usize) -> bool {
        true
    }

    fn unlock(&self, _nmethod_id: usize) {}

    fn is_safe(&self, _nmethod_id: usize) -> bool {
        true
    }
}
