/*
 * Port of OpenJDK 25 HotSpot vframe (share/runtime/vframe.hpp / vframe.cpp)
 *
 * Virtual stack frames representing source-level Java activations. A single
 * compiled physical frame can unfold into multiple inlined `CompiledVFrame`
 * activations via `ScopeDesc` debugging metadata.
 *
 * Hierarchy modeled:
 *   - `VFrame` (enum / wrapper)
 *     - `JavaVFrame`
 *       - `InterpretedVFrame`
 *       - `CompiledVFrame`
 *     - `ExternalVFrame`
 *       - `EntryVFrame`
 *   - `MonitorInfo`
 *   - `VFrameStream`
 */

use super::frame::{Frame, FrameType};
use super::handles::Handle;
use super::registerMap::{ProcessFrames, RegisterMap, UpdateMap, WalkContinuation};
use super::stackValueCollection::StackValueCollection;
use crate::share::oops::oop::Oop;

/// HotSpot `MonitorInfo` — describes one locked monitor held by a `JavaVFrame`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonitorInfo {
    owner: Handle,
    lock_id: usize,
    eliminated: bool,
    owner_is_scalar_replaced: bool,
}

impl MonitorInfo {
    pub fn new(
        owner: Oop,
        lock_id: usize,
        eliminated: bool,
        owner_is_scalar_replaced: bool,
    ) -> Self {
        Self {
            owner: Handle::new(owner),
            lock_id,
            eliminated,
            owner_is_scalar_replaced,
        }
    }

    #[inline]
    pub fn owner(&self) -> Oop {
        self.owner.resolve()
    }

    #[inline]
    pub fn owner_handle(&self) -> Handle {
        self.owner
    }

    #[inline]
    pub fn lock_id(&self) -> usize {
        self.lock_id
    }

    #[inline]
    pub fn eliminated(&self) -> bool {
        self.eliminated
    }

    #[inline]
    pub fn owner_is_scalar_replaced(&self) -> bool {
        self.owner_is_scalar_replaced
    }
}

/// Virtual frame method & bytecode state (`InterpretedVFrame`).
#[derive(Debug, Clone)]
pub struct InterpretedVFrame {
    pub frame: Frame,
    pub reg_map: RegisterMap,
    pub locals: StackValueCollection,
    pub expressions: StackValueCollection,
    pub monitors: Vec<MonitorInfo>,
}

impl InterpretedVFrame {
    pub fn new(frame: Frame, reg_map: RegisterMap) -> Self {
        Self {
            frame,
            reg_map,
            locals: StackValueCollection::new(),
            expressions: StackValueCollection::new(),
            monitors: Vec::new(),
        }
    }

    #[inline]
    pub fn bci(&self) -> i32 {
        self.frame.bci as i32
    }

    #[inline]
    pub fn method_name(&self) -> &[u8] {
        &self.frame.name
    }

    #[inline]
    pub fn holder_name(&self) -> &[u8] {
        &self.frame.holder
    }

    #[inline]
    pub fn locals(&self) -> &StackValueCollection {
        &self.locals
    }

    #[inline]
    pub fn expressions(&self) -> &StackValueCollection {
        &self.expressions
    }

    #[inline]
    pub fn monitors(&self) -> &[MonitorInfo] {
        &self.monitors
    }

    pub fn set_locals(&mut self, values: StackValueCollection) {
        self.locals = values;
    }

    pub fn set_expressions(&mut self, values: StackValueCollection) {
        self.expressions = values;
    }
}

/// Inlined scope metadata for a `CompiledVFrame` (models HotSpot `ScopeDesc`).
#[derive(Debug, Clone)]
pub struct CompiledScope {
    pub holder: Vec<u8>,
    pub method_name: Vec<u8>,
    pub descriptor: Vec<u8>,
    pub bci: i32,
    pub reexecute: bool,
    pub return_oop: bool,
    pub locals: StackValueCollection,
    pub expressions: StackValueCollection,
    pub monitors: Vec<MonitorInfo>,
}

impl CompiledScope {
    pub fn new(holder: &[u8], method_name: &[u8], descriptor: &[u8], bci: i32) -> Self {
        Self {
            holder: holder.to_vec(),
            method_name: method_name.to_vec(),
            descriptor: descriptor.to_vec(),
            bci,
            reexecute: false,
            return_oop: false,
            locals: StackValueCollection::new(),
            expressions: StackValueCollection::new(),
            monitors: Vec::new(),
        }
    }
}

/// Virtual frame for a JIT-compiled activation (`CompiledVFrame`).
/// A single physical compiled frame holds a chain of `scopes` from outermost
/// (index 0) to innermost (last index); `scope_index` points to the current
/// virtual activation.
#[derive(Debug, Clone)]
pub struct CompiledVFrame {
    pub frame: Frame,
    pub reg_map: RegisterMap,
    /// Inlined scopes ordered outermost (0) .. innermost (len-1).
    pub scopes: Vec<CompiledScope>,
    /// Active scope index within `scopes`.
    pub scope_index: usize,
    /// Whether this vframe may be deoptimized (`may_be_imprecise`).
    pub may_be_imprecise: bool,
}

impl CompiledVFrame {
    pub fn new(frame: Frame, reg_map: RegisterMap, scopes: Vec<CompiledScope>) -> Self {
        let scope_index = scopes.len().saturating_sub(1);
        Self {
            frame,
            reg_map,
            scopes,
            scope_index,
            may_be_imprecise: false,
        }
    }

    pub fn from_single_frame(frame: Frame, reg_map: RegisterMap) -> Self {
        let scope = CompiledScope::new(
            &frame.holder,
            &frame.name,
            &frame.descriptor,
            frame.bci as i32,
        );
        Self::new(frame, reg_map, vec![scope])
    }

    #[inline]
    pub fn current_scope(&self) -> Option<&CompiledScope> {
        self.scopes.get(self.scope_index)
    }

    #[inline]
    pub fn current_scope_mut(&mut self) -> Option<&mut CompiledScope> {
        self.scopes.get_mut(self.scope_index)
    }

    /// True if this is the outermost scope in the compiled physical frame.
    #[inline]
    pub fn is_top(&self) -> bool {
        self.scope_index == 0
    }

    /// Unfolds to the caller scope within the same compiled physical frame, if any.
    pub fn inlined_sender(&self) -> Option<Self> {
        if self.scope_index == 0 {
            return None;
        }
        let mut next = self.clone();
        next.scope_index -= 1;
        Some(next)
    }

    #[inline]
    pub fn bci(&self) -> i32 {
        self.current_scope()
            .map(|s| s.bci)
            .unwrap_or(self.frame.bci as i32)
    }

    #[inline]
    pub fn method_name(&self) -> &[u8] {
        self.current_scope()
            .map(|s| s.method_name.as_slice())
            .unwrap_or(self.frame.name.as_slice())
    }

    #[inline]
    pub fn holder_name(&self) -> &[u8] {
        self.current_scope()
            .map(|s| s.holder.as_slice())
            .unwrap_or(self.frame.holder.as_slice())
    }

    #[inline]
    pub fn locals(&self) -> Option<&StackValueCollection> {
        self.current_scope().map(|s| &s.locals)
    }

    #[inline]
    pub fn expressions(&self) -> Option<&StackValueCollection> {
        self.current_scope().map(|s| &s.expressions)
    }

    #[inline]
    pub fn monitors(&self) -> &[MonitorInfo] {
        self.current_scope()
            .map(|s| s.monitors.as_slice())
            .unwrap_or(&[])
    }
}

/// Non-Java external frame (`ExternalVFrame` / `EntryVFrame`).
#[derive(Debug, Clone)]
pub struct EntryVFrame {
    pub frame: Frame,
    pub reg_map: RegisterMap,
}

impl EntryVFrame {
    pub fn new(frame: Frame, reg_map: RegisterMap) -> Self {
        Self { frame, reg_map }
    }
}

/// Unified `JavaVFrame` enum covering interpreted and compiled Java activations.
#[derive(Debug, Clone)]
pub enum JavaVFrame {
    Interpreted(InterpretedVFrame),
    Compiled(CompiledVFrame),
}

impl JavaVFrame {
    pub fn bci(&self) -> i32 {
        match self {
            Self::Interpreted(ivf) => ivf.bci(),
            Self::Compiled(cvf) => cvf.bci(),
        }
    }

    pub fn method_name(&self) -> &[u8] {
        match self {
            Self::Interpreted(ivf) => ivf.method_name(),
            Self::Compiled(cvf) => cvf.method_name(),
        }
    }

    pub fn holder_name(&self) -> &[u8] {
        match self {
            Self::Interpreted(ivf) => ivf.holder_name(),
            Self::Compiled(cvf) => cvf.holder_name(),
        }
    }

    pub fn is_interpreted(&self) -> bool {
        matches!(self, Self::Interpreted(_))
    }

    pub fn is_compiled(&self) -> bool {
        matches!(self, Self::Compiled(_))
    }

    pub fn monitors(&self) -> &[MonitorInfo] {
        match self {
            Self::Interpreted(ivf) => ivf.monitors(),
            Self::Compiled(cvf) => cvf.monitors(),
        }
    }

    pub fn frame(&self) -> &Frame {
        match self {
            Self::Interpreted(ivf) => &ivf.frame,
            Self::Compiled(cvf) => &cvf.frame,
        }
    }
}

/// Top-level HotSpot `vframe` abstraction.
#[derive(Debug, Clone)]
pub enum VFrame {
    Java(JavaVFrame),
    Entry(EntryVFrame),
    External(EntryVFrame),
}

impl VFrame {
    /// Factory matching HotSpot `vframe::new_vframe`.
    pub fn new_vframe(frame: Frame, reg_map: RegisterMap) -> Self {
        match frame.frame_type() {
            FrameType::InterpreterFrame => {
                Self::Java(JavaVFrame::Interpreted(InterpretedVFrame::new(frame, reg_map)))
            }
            FrameType::CompiledFrame => Self::Java(JavaVFrame::Compiled(
                CompiledVFrame::from_single_frame(frame, reg_map),
            )),
            FrameType::EntryFrame => Self::Entry(EntryVFrame::new(frame, reg_map)),
            _ => Self::External(EntryVFrame::new(frame, reg_map)),
        }
    }

    #[inline]
    pub fn is_java_frame(&self) -> bool {
        matches!(self, Self::Java(_))
    }

    #[inline]
    pub fn is_interpreted_frame(&self) -> bool {
        matches!(self, Self::Java(JavaVFrame::Interpreted(_)))
    }

    #[inline]
    pub fn is_compiled_frame(&self) -> bool {
        matches!(self, Self::Java(JavaVFrame::Compiled(_)))
    }

    #[inline]
    pub fn is_entry_frame(&self) -> bool {
        matches!(self, Self::Entry(_))
    }

    #[inline]
    pub fn is_top(&self) -> bool {
        match self {
            Self::Java(JavaVFrame::Compiled(cvf)) => cvf.is_top(),
            _ => true,
        }
    }

    pub fn as_java(&self) -> Option<&JavaVFrame> {
        match self {
            Self::Java(jvf) => Some(jvf),
            _ => None,
        }
    }
}

/// HotSpot `vframeStream` — fast forward-only stream over Java `VFrame`s
/// (skipping non-Java frames and unfolding compiled inlined scopes).
#[derive(Debug, Clone)]
pub struct VFrameStream {
    vframes: Vec<JavaVFrame>,
    cursor: usize,
    reg_map: RegisterMap,
}

impl VFrameStream {
    /// Builds a `VFrameStream` from a sequence of physical `VFrame`s (innermost first),
    /// automatically unfolding compiled inlined scopes and skipping non-Java frames.
    pub fn from_vframes(thread_id: u64, frames: Vec<VFrame>) -> Self {
        let mut expanded = Vec::new();
        for vf in frames {
            if let VFrame::Java(jvf) = vf {
                match jvf {
                    JavaVFrame::Interpreted(ivf) => expanded.push(JavaVFrame::Interpreted(ivf)),
                    JavaVFrame::Compiled(mut cvf) => loop {
                        let next = cvf.inlined_sender();
                        expanded.push(JavaVFrame::Compiled(cvf));
                        match next {
                            Some(n) => cvf = n,
                            None => break,
                        }
                    },
                }
            }
        }
        Self {
            vframes: expanded,
            cursor: 0,
            reg_map: RegisterMap::new(
                thread_id,
                UpdateMap::Skip,
                ProcessFrames::Include,
                WalkContinuation::Include,
            ),
        }
    }

    #[inline]
    pub fn at_end(&self) -> bool {
        self.cursor >= self.vframes.len()
    }

    #[inline]
    pub fn current(&self) -> Option<&JavaVFrame> {
        self.vframes.get(self.cursor)
    }

    #[inline]
    pub fn next(&mut self) {
        if self.cursor < self.vframes.len() {
            self.cursor += 1;
        }
    }

    #[inline]
    pub fn bci(&self) -> i32 {
        self.current().map(|v| v.bci()).unwrap_or(-1)
    }

    #[inline]
    pub fn register_map(&self) -> &RegisterMap {
        &self.reg_map
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vframe_stream_unfolds_inlined_compiled_scopes() {
        let raw = Frame::compiled(0, b"pkg/Outer", b"outer", b"()V", 12, 1);
        let reg_map = RegisterMap::new(
            1,
            UpdateMap::Skip,
            ProcessFrames::Skip,
            WalkContinuation::Skip,
        );
        let outer_scope = CompiledScope::new(b"pkg/Outer", b"outer", b"()V", 12);
        let inner_scope = CompiledScope::new(b"pkg/Inner", b"inner", b"()V", 4);
        let cvf = CompiledVFrame::new(raw, reg_map.clone(), vec![outer_scope, inner_scope]);
        let entry = VFrame::new_vframe(Frame::blob(1, FrameType::EntryFrame, 1), reg_map);

        let mut stream = VFrameStream::from_vframes(
            1,
            vec![VFrame::Java(JavaVFrame::Compiled(cvf)), entry],
        );

        assert!(!stream.at_end());
        assert_eq!(stream.current().unwrap().method_name(), b"inner");
        assert_eq!(stream.bci(), 4);

        stream.next();
        assert!(!stream.at_end());
        assert_eq!(stream.current().unwrap().method_name(), b"outer");
        assert_eq!(stream.bci(), 12);

        stream.next();
        assert!(stream.at_end());
    }
}
