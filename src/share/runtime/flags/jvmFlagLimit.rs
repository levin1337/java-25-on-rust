/*
 * Port of OpenJDK 25 HotSpot JVMFlagLimit (share/runtime/flags/jvmFlagLimit.hpp / jvmFlagLimit.cpp)
 *
 * Stores per-flag range bounds and constraint functions with validation phases
 * (AtParse, AfterErgo, AfterMemoryInit).
 */

use super::jvmFlag::{JVMFlagError, JVMFlagRegistry, JVMFlagValue};
use super::jvmFlagConstraintsCompiler;
use super::jvmFlagConstraintsRuntime;
use parking_lot::RwLock;
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum JVMFlagConstraintPhase {
    AtParse = 0,
    AfterErgo = 1,
    AfterMemoryInit = 2,
}

/// Inclusive range bounds for numeric JVM flags.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum JVMFlagRange {
    Int(i32, i32),
    Uint(u32, u32),
    Intx(isize, isize),
    Uintx(usize, usize),
    Uint64(u64, u64),
    SizeT(usize, usize),
    Double(f64, f64),
}

impl JVMFlagRange {
    pub fn check(&self, val: &JVMFlagValue) -> JVMFlagError {
        let ok = match (self, val) {
            (Self::Int(lo, hi), JVMFlagValue::Int(v)) => v >= lo && v <= hi,
            (Self::Uint(lo, hi), JVMFlagValue::Uint(v)) => v >= lo && v <= hi,
            (Self::Intx(lo, hi), JVMFlagValue::Intx(v)) => v >= lo && v <= hi,
            (Self::Uintx(lo, hi), JVMFlagValue::Uintx(v)) => v >= lo && v <= hi,
            (Self::Uint64(lo, hi), JVMFlagValue::Uint64(v)) => v >= lo && v <= hi,
            (Self::SizeT(lo, hi), JVMFlagValue::SizeT(v)) => v >= lo && v <= hi,
            (Self::Double(lo, hi), JVMFlagValue::Double(v)) => v >= lo && v <= hi,
            _ => return JVMFlagError::WRONG_FORMAT,
        };
        if ok {
            JVMFlagError::SUCCESS
        } else {
            JVMFlagError::OUT_OF_BOUNDS
        }
    }

    pub fn format_range(&self) -> String {
        match self {
            Self::Int(lo, hi) => format!("[ {lo} ... {hi} ]"),
            Self::Uint(lo, hi) => format!("[ {lo} ... {hi} ]"),
            Self::Intx(lo, hi) => format!("[ {lo} ... {hi} ]"),
            Self::Uintx(lo, hi) => format!("[ {lo} ... {hi} ]"),
            Self::Uint64(lo, hi) => format!("[ {lo} ... {hi} ]"),
            Self::SizeT(lo, hi) => format!("[ {lo} ... {hi} ]"),
            Self::Double(lo, hi) => format!("[ {lo:.6} ... {hi:.6} ]"),
        }
    }
}

pub type JVMFlagConstraintFn = fn(&JVMFlagValue, bool) -> JVMFlagError;

/// Range and/or constraint metadata for a single `JVMFlag`.
#[derive(Clone)]
pub struct JVMFlagLimit {
    pub flag_name: String,
    pub range: Option<JVMFlagRange>,
    pub constraint: Option<JVMFlagConstraintFn>,
    pub phase: JVMFlagConstraintPhase,
}

impl JVMFlagLimit {
    pub const HAS_RANGE: u8 = 1;
    pub const HAS_CONSTRAINT: u8 = 2;

    pub fn new(
        flag_name: impl Into<String>,
        range: Option<JVMFlagRange>,
        constraint: Option<JVMFlagConstraintFn>,
        phase: JVMFlagConstraintPhase,
    ) -> Self {
        Self {
            flag_name: flag_name.into(),
            range,
            constraint,
            phase,
        }
    }

    pub fn kind(&self) -> u8 {
        let mut k = 0;
        if self.range.is_some() {
            k |= Self::HAS_RANGE;
        }
        if self.constraint.is_some() {
            k |= Self::HAS_CONSTRAINT;
        }
        k
    }

    pub fn check_range(&self, val: &JVMFlagValue) -> JVMFlagError {
        match &self.range {
            Some(r) => r.check(val),
            None => JVMFlagError::SUCCESS,
        }
    }

    pub fn check_constraint(&self, val: &JVMFlagValue, verbose: bool) -> JVMFlagError {
        match self.constraint {
            Some(func) => func(val, verbose),
            None => JVMFlagError::SUCCESS,
        }
    }
}

pub struct JVMFlagLimitTable {
    limits: HashMap<String, JVMFlagLimit>,
    validating_phase: JVMFlagConstraintPhase,
}

static GLOBAL_LIMIT_TABLE: OnceLock<RwLock<JVMFlagLimitTable>> = OnceLock::new();

impl JVMFlagLimitTable {
    fn init_default() -> Self {
        let mut table = Self {
            limits: HashMap::new(),
            validating_phase: JVMFlagConstraintPhase::AtParse,
        };
        let defaults = vec![
            JVMFlagLimit::new(
                "ObjectAlignmentInBytes",
                Some(JVMFlagRange::Intx(8, 256)),
                Some(jvmFlagConstraintsRuntime::ObjectAlignmentInBytesConstraintFunc),
                JVMFlagConstraintPhase::AtParse,
            ),
            JVMFlagLimit::new(
                "ContendedPaddingWidth",
                Some(JVMFlagRange::Intx(0, 8192)),
                Some(jvmFlagConstraintsRuntime::ContendedPaddingWidthConstraintFunc),
                JVMFlagConstraintPhase::AfterErgo,
            ),
            JVMFlagLimit::new(
                "ActiveProcessorCount",
                Some(JVMFlagRange::Int(-1, i32::MAX)),
                None,
                JVMFlagConstraintPhase::AtParse,
            ),
            JVMFlagLimit::new(
                "LockingMode",
                Some(JVMFlagRange::Int(0, 2)),
                None,
                JVMFlagConstraintPhase::AtParse,
            ),
            JVMFlagLimit::new(
                "ThreadStackSize",
                Some(JVMFlagRange::Intx(0, 1024 * 1024)),
                None,
                JVMFlagConstraintPhase::AtParse,
            ),
            JVMFlagLimit::new(
                "CICompilerCount",
                Some(JVMFlagRange::Intx(1, 1024)),
                Some(jvmFlagConstraintsCompiler::CICompilerCountConstraintFunc),
                JVMFlagConstraintPhase::AfterErgo,
            ),
            JVMFlagLimit::new(
                "CompileThreshold",
                Some(JVMFlagRange::Intx(0, i32::MAX as isize)),
                Some(jvmFlagConstraintsCompiler::CompileThresholdConstraintFunc),
                JVMFlagConstraintPhase::AtParse,
            ),
            JVMFlagLimit::new(
                "ReservedCodeCacheSize",
                Some(JVMFlagRange::Uintx(4 * 1024 * 1024, 2 * 1024 * 1024 * 1024)),
                Some(jvmFlagConstraintsCompiler::ReservedCodeCacheSizeConstraintFunc),
                JVMFlagConstraintPhase::AfterErgo,
            ),
            JVMFlagLimit::new(
                "SafepointTimeoutDelay",
                Some(JVMFlagRange::Intx(0, isize::MAX)),
                None,
                JVMFlagConstraintPhase::AtParse,
            ),
            JVMFlagLimit::new(
                "MonitorDeflationMax",
                Some(JVMFlagRange::Intx(1024, isize::MAX)),
                None,
                JVMFlagConstraintPhase::AtParse,
            ),
        ];
        for limit in defaults {
            table.limits.insert(limit.flag_name.clone(), limit);
        }
        table
    }

    pub fn global() -> &'static RwLock<JVMFlagLimitTable> {
        GLOBAL_LIMIT_TABLE.get_or_init(|| RwLock::new(Self::init_default()))
    }

    pub fn register(&mut self, limit: JVMFlagLimit) {
        self.limits.insert(limit.flag_name.clone(), limit);
    }

    pub fn get(&self, name: &str) -> Option<&JVMFlagLimit> {
        self.limits.get(name)
    }

    pub fn validating_phase(&self) -> JVMFlagConstraintPhase {
        self.validating_phase
    }

    pub fn set_validating_phase(&mut self, phase: JVMFlagConstraintPhase) {
        self.validating_phase = phase;
    }
}

pub fn get_range(flag_name: &str) -> Option<JVMFlagRange> {
    JVMFlagLimitTable::global()
        .read()
        .get(flag_name)
        .and_then(|l| l.range)
}

pub fn get_constraint(flag_name: &str) -> Option<JVMFlagConstraintFn> {
    JVMFlagLimitTable::global()
        .read()
        .get(flag_name)
        .and_then(|l| l.constraint)
}

pub fn check_range_for(flag_name: &str, value: &JVMFlagValue) -> JVMFlagError {
    if let Some(limit) = JVMFlagLimitTable::global().read().get(flag_name) {
        limit.check_range(value)
    } else {
        JVMFlagError::SUCCESS
    }
}

pub fn check_constraint_for(flag_name: &str, value: &JVMFlagValue, verbose: bool) -> JVMFlagError {
    if let Some(limit) = JVMFlagLimitTable::global().read().get(flag_name) {
        limit.check_constraint(value, verbose)
    } else {
        JVMFlagError::SUCCESS
    }
}

/// Validates all registered flag ranges against current values.
pub fn check_all_ranges() -> bool {
    let reg = JVMFlagRegistry::global().read();
    let table = JVMFlagLimitTable::global().read();
    let mut ok = true;
    for (name, limit) in &table.limits {
        if let Some(flag) = reg.find_declared(name) {
            if limit.check_range(&flag.value) != JVMFlagError::SUCCESS {
                ok = false;
            }
        }
    }
    ok
}

/// Validates all constraints registered for the given `phase`.
pub fn check_all_constraints(phase: JVMFlagConstraintPhase) -> bool {
    {
        let mut table = JVMFlagLimitTable::global().write();
        table.set_validating_phase(phase);
    }
    let reg = JVMFlagRegistry::global().read();
    let table = JVMFlagLimitTable::global().read();
    let mut ok = true;
    for (name, limit) in &table.limits {
        if limit.phase == phase {
            if let Some(flag) = reg.find_declared(name) {
                if limit.check_constraint(&flag.value, true) != JVMFlagError::SUCCESS {
                    ok = false;
                }
            }
        }
    }
    ok
}
