/*
 * Port of OpenJDK 25 HotSpot TrainingData (share/oops/trainingData.hpp, trainingData.cpp)
 *
 * Project Leyden AOT training-data metadata hierarchy:
 * - `TrainingData` / `TrainingDataKey` / `TrainingDataSet`
 * - `KlassTrainingData`: per-class initialization & compilation dependency graph
 * - `MethodTrainingData`: per-method compilation tier mask & top-level compile records
 * - `CompileTrainingData`: per-JIT-task initialization dependencies & memoized CI records
 */

use super::metadata::{Metadata, MetadataType};
use super::symbol::Symbol;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::Arc;

/// Global AOT training mode flags (`AOTRecordTraining` / `AOTReplayTraining`).
static AOT_RECORD_TRAINING: AtomicBool = AtomicBool::new(false);
static AOT_REPLAY_TRAINING: AtomicBool = AtomicBool::new(false);

/// Key identifying a metadata object in a `TrainingDataSet` (`TrainingData::Key`).
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TrainingDataKey {
    pub id: u64,
    pub name: Symbol,
}

impl TrainingDataKey {
    #[inline]
    pub fn new(id: u64, name: Symbol) -> Self {
        Self { id, name }
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.id == 0 && self.name.is_empty()
    }
}

/// Dependency list (`TrainingData::DepList<E>`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DepList<E> {
    deps: Vec<E>,
}

impl<E: PartialEq> DepList<E> {
    #[inline]
    pub fn new() -> Self {
        Self { deps: Vec::new() }
    }

    #[inline]
    pub fn length(&self) -> usize {
        self.deps.len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.deps.is_empty()
    }

    #[inline]
    pub fn at(&self, i: usize) -> &E {
        &self.deps[i]
    }

    #[inline]
    pub fn contains(&self, dep: &E) -> bool {
        self.deps.contains(dep)
    }

    pub fn append(&mut self, dep: E) {
        self.deps.push(dep);
    }

    pub fn append_if_missing(&mut self, dep: E) -> bool {
        if self.deps.contains(&dep) {
            false
        } else {
            self.deps.push(dep);
            true
        }
    }

    pub fn remove_if_existing(&mut self, dep: &E) -> bool {
        if let Some(pos) = self.deps.iter().position(|d| d == dep) {
            self.deps.remove(pos);
            true
        } else {
            false
        }
    }

    pub fn clear(&mut self) {
        self.deps.clear();
    }

    pub fn iter(&self) -> std::slice::Iter<'_, E> {
        self.deps.iter()
    }
}

/// Training data associated with an `InstanceKlass` (`KlassTrainingData`).
#[derive(Clone, Debug)]
pub struct KlassTrainingData {
    pub key: TrainingDataKey,
    pub class_name: Symbol,
    pub initialized: bool,
    /// Compile IDs that depend on this class being initialized.
    pub comp_deps: DepList<i32>,
}

impl KlassTrainingData {
    pub fn new(id: u64, class_name: Symbol) -> Self {
        Self {
            key: TrainingDataKey::new(id, class_name.clone()),
            class_name,
            initialized: false,
            comp_deps: DepList::new(),
        }
    }

    #[inline]
    pub fn name(&self) -> &Symbol {
        &self.class_name
    }

    pub fn add_comp_dep(&mut self, compile_id: i32) {
        self.comp_deps.append_if_missing(compile_id);
    }

    pub fn remove_comp_dep(&mut self, compile_id: i32) {
        self.comp_deps.remove_if_existing(&compile_id);
    }

    pub fn notice_fully_initialized(&mut self) {
        self.initialized = true;
    }
}

impl Metadata for KlassTrainingData {
    fn metadata_type(&self) -> MetadataType {
        MetadataType::Klass
    }

    fn size_in_words(&self) -> usize {
        size_of::<Self>() / size_of::<usize>()
    }

    fn internal_name(&self) -> &str {
        "{ klass training data }"
    }
}

/// Training data associated with a single JIT compilation task (`CompileTrainingData`).
#[derive(Debug)]
pub struct CompileTrainingData {
    pub method_key: TrainingDataKey,
    pub level: i16,
    pub compile_id: i32,
    /// Classes (by key) that must be initialized before this compile runs.
    pub init_deps: DepList<TrainingDataKey>,
    init_deps_left: AtomicI32,
    /// Memoized `InlineSmallCode` instruction-size answers keyed by callee method key.
    pub inline_instructions_size: HashMap<TrainingDataKey, i32>,
}

impl Clone for CompileTrainingData {
    fn clone(&self) -> Self {
        Self {
            method_key: self.method_key.clone(),
            level: self.level,
            compile_id: self.compile_id,
            init_deps: self.init_deps.clone(),
            init_deps_left: AtomicI32::new(self.init_deps_left.load(Ordering::Relaxed)),
            inline_instructions_size: self.inline_instructions_size.clone(),
        }
    }
}

impl CompileTrainingData {
    pub fn new(method_key: TrainingDataKey, level: i16, compile_id: i32) -> Self {
        Self {
            method_key,
            level,
            compile_id,
            init_deps: DepList::new(),
            init_deps_left: AtomicI32::new(0),
            inline_instructions_size: HashMap::new(),
        }
    }

    pub fn add_init_dep(&mut self, klass_key: TrainingDataKey) {
        if self.init_deps.append_if_missing(klass_key) {
            self.init_deps_left.fetch_add(1, Ordering::SeqCst);
        }
    }

    pub fn dec_init_deps_left(&self) -> i32 {
        self.init_deps_left.fetch_sub(1, Ordering::SeqCst) - 1
    }

    #[inline]
    pub fn init_deps_left(&self) -> i32 {
        self.init_deps_left.load(Ordering::Acquire)
    }

    pub fn record_inline_instructions_size(&mut self, callee: TrainingDataKey, size: i32) {
        self.inline_instructions_size.entry(callee).or_insert(size);
    }

    pub fn find_inline_instructions_size(&self, callee: &TrainingDataKey) -> Option<i32> {
        self.inline_instructions_size.get(callee).copied()
    }
}

/// Training data associated with a Java `Method` (`MethodTrainingData`).
#[derive(Clone, Debug)]
pub struct MethodTrainingData {
    pub key: TrainingDataKey,
    pub klass_key: TrainingDataKey,
    pub name: Symbol,
    pub signature: Symbol,
    pub highest_top_level: i32,
    pub level_mask: u32,
    pub was_toplevel: bool,
    /// Last top-level compilation per tier (levels 1..=4).
    pub last_toplevel_compiles: [Option<Arc<CompileTrainingData>>; 4],
}

impl MethodTrainingData {
    pub fn new(id: u64, klass_key: TrainingDataKey, name: Symbol, signature: Symbol) -> Self {
        Self {
            key: TrainingDataKey::new(id, name.clone()),
            klass_key,
            name,
            signature,
            highest_top_level: 0,
            level_mask: 0,
            was_toplevel: false,
            last_toplevel_compiles: [None, None, None, None],
        }
    }

    #[inline]
    pub const fn level_bit(level: i32) -> u32 {
        if level >= 0 && level < 16 {
            1u32 << (level as u32)
        } else {
            0
        }
    }

    #[inline]
    pub fn saw_level(&self, level: i32) -> bool {
        (self.level_mask & Self::level_bit(level)) != 0
    }

    #[inline]
    pub fn only_inlined(&self) -> bool {
        !self.was_toplevel
    }

    pub fn notice_compilation(&mut self, level: i32, inlined: bool) {
        if !inlined {
            self.was_toplevel = true;
            if level > self.highest_top_level {
                self.highest_top_level = level;
            }
        }
        self.level_mask |= Self::level_bit(level);
    }

    pub fn set_last_toplevel_compile(&mut self, level: i32, ctd: Arc<CompileTrainingData>) {
        if (1..=4).contains(&level) {
            self.last_toplevel_compiles[(level - 1) as usize] = Some(ctd);
        }
    }

    pub fn last_toplevel_compile(&self, level: i32) -> Option<&Arc<CompileTrainingData>> {
        if (1..=4).contains(&level) {
            self.last_toplevel_compiles[(level - 1) as usize].as_ref()
        } else {
            None
        }
    }
}

/// Polymorphic container for any training-data variant (`TrainingData`).
#[derive(Clone, Debug)]
pub enum TrainingData {
    Klass(KlassTrainingData),
    Method(MethodTrainingData),
    Compile(CompileTrainingData),
}

impl TrainingData {
    #[inline]
    pub fn have_data() -> bool {
        AOT_REPLAY_TRAINING.load(Ordering::Acquire)
    }

    #[inline]
    pub fn need_data() -> bool {
        AOT_RECORD_TRAINING.load(Ordering::Acquire)
    }

    pub fn set_record_training(enabled: bool) {
        AOT_RECORD_TRAINING.store(enabled, Ordering::Release);
    }

    pub fn set_replay_training(enabled: bool) {
        AOT_REPLAY_TRAINING.store(enabled, Ordering::Release);
    }
}

/// Cycle-safe visitor set (`TrainingData::Visitor`).
#[derive(Debug, Default)]
pub struct TrainingDataVisitor {
    visited: HashSet<TrainingDataKey>,
}

impl TrainingDataVisitor {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_visited(&self, key: &TrainingDataKey) -> bool {
        self.visited.contains(key)
    }

    pub fn visit(&mut self, key: TrainingDataKey) -> bool {
        self.visited.insert(key)
    }
}

/// Registry of collected training data during a training run (`TrainingData::TrainingDataSet`).
#[derive(Debug, Default)]
pub struct TrainingDataSet {
    entries: HashMap<TrainingDataKey, TrainingData>,
    snapshotted: bool,
}

impl TrainingDataSet {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn snapshot(&mut self) {
        self.snapshotted = true;
    }

    pub fn can_add(&self) -> bool {
        !self.snapshotted
    }

    pub fn install(&mut self, key: TrainingDataKey, td: TrainingData) -> bool {
        if self.snapshotted || key.is_empty() {
            return false;
        }
        self.entries.entry(key).or_insert(td);
        true
    }

    pub fn find(&self, key: &TrainingDataKey) -> Option<&TrainingData> {
        self.entries.get(key)
    }

    pub fn remove(&mut self, key: &TrainingDataKey) -> Option<TrainingData> {
        self.entries.remove(key)
    }

    pub fn size(&self) -> usize {
        self.entries.len()
    }
}
