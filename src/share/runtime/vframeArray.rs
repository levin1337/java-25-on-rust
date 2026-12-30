/*
 * Port of OpenJDK 25 HotSpot vframeArray (share/runtime/vframeArray.hpp / vframeArray.cpp)
 *
 * Intermediate deoptimization staging buffer holding unpacked `VFrameArrayElement`
 * entries produced from a compiled `nmethod` frame so the runtime can materialize
 * one or more interpreted frames on the thread's stack (`unpack_to_stack`).
 */

use super::frame::Frame;
use super::stackValueCollection::StackValueCollection;
use super::vframe::{CompiledVFrame, MonitorInfo};

/// One unpacked virtual frame element inside a `VFrameArray` (`vframeArrayElement`).
#[derive(Debug, Clone)]
pub struct VFrameArrayElement {
    /// Declaring class internal name.
    pub holder: Vec<u8>,
    /// Method name.
    pub method_name: Vec<u8>,
    /// Method descriptor.
    pub descriptor: Vec<u8>,
    /// Target interpreter bytecode index.
    pub bci: i32,
    /// True if the bytecode at `bci` must be re-executed after deoptimization.
    pub reexecute: bool,
    /// True if this element is the top (innermost) frame in the deopt pack.
    pub is_top_frame: bool,
    /// Unpacked local variable slots.
    pub locals: StackValueCollection,
    /// Unpacked operand expression stack slots.
    pub expressions: StackValueCollection,
    /// Unpacked monitor locks (oldest -> youngest).
    pub monitors: Vec<MonitorInfo>,
}

impl VFrameArrayElement {
    /// Populates a `VFrameArrayElement` from a `CompiledVFrame` scope (`fill_in`).
    pub fn fill_in(cvf: &CompiledVFrame, is_top_frame: bool) -> Self {
        if let Some(scope) = cvf.current_scope() {
            Self {
                holder: scope.holder.clone(),
                method_name: scope.method_name.clone(),
                descriptor: scope.descriptor.clone(),
                bci: scope.bci,
                reexecute: scope.reexecute,
                is_top_frame,
                locals: scope.locals.clone(),
                expressions: scope.expressions.clone(),
                monitors: scope.monitors.clone(),
            }
        } else {
            Self {
                holder: cvf.frame.holder.clone(),
                method_name: cvf.frame.name.clone(),
                descriptor: cvf.frame.descriptor.clone(),
                bci: cvf.frame.bci as i32,
                reexecute: false,
                is_top_frame,
                locals: StackValueCollection::new(),
                expressions: StackValueCollection::new(),
                monitors: Vec::new(),
            }
        }
    }

    #[inline]
    pub fn bci(&self) -> i32 {
        self.bci
    }

    #[inline]
    pub fn should_reexecute(&self) -> bool {
        self.reexecute
    }

    /// Computes the interpreter frame word size required for this element.
    pub fn interpreter_frame_words(&self) -> usize {
        // Base interpreter frame header + locals + expressions + 2 words per monitor
        8 + self.locals.size() + self.expressions.size() + self.monitors.len() * 2
    }
}

/// HotSpot `vframeArray` — holds the chain of `VFrameArrayElement`s created
/// during `Deoptimization::fetch_unroll_info` and consumed during
/// `Deoptimization::unpack_frames`.
#[derive(Debug, Clone)]
pub struct VFrameArray {
    /// Owning Java thread id.
    owner_thread_id: u64,
    /// Original compiled frame being deoptimized.
    original: Frame,
    /// Caller frame of the compiled frame.
    caller: Option<Frame>,
    /// Unpacked elements ordered innermost (index 0) -> outermost (last).
    elements: Vec<VFrameArrayElement>,
    /// Total stack frame size in words across all unpacked interpreter frames.
    frame_size: usize,
    /// Optional saved return value (raw bits) across deopt.
    return_value_bits: u64,
    /// Deoptimization unpack kind (0 = UnpackDeopt, 1 = UnpackException, 2 = UnpackUncommonTrap).
    unpack_kind: i32,
}

impl VFrameArray {
    pub const UNPACK_DEOPT: i32 = 0;
    pub const UNPACK_EXCEPTION: i32 = 1;
    pub const UNPACK_UNCOMMON_TRAP: i32 = 2;

    /// Allocates and populates a `VFrameArray` by unfolding a `CompiledVFrame`.
    pub fn allocate(
        owner_thread_id: u64,
        original: Frame,
        caller: Option<Frame>,
        mut cvf: CompiledVFrame,
        unpack_kind: i32,
    ) -> Self {
        let mut elements = Vec::new();
        let mut is_top = true;
        loop {
            let next = cvf.inlined_sender();
            elements.push(VFrameArrayElement::fill_in(&cvf, is_top));
            is_top = false;
            match next {
                Some(n) => cvf = n,
                None => break,
            }
        }
        let frame_size = elements.iter().map(|e| e.interpreter_frame_words()).sum();
        Self {
            owner_thread_id,
            original,
            caller,
            elements,
            frame_size,
            return_value_bits: 0,
            unpack_kind,
        }
    }

    #[inline]
    pub fn owner_thread_id(&self) -> u64 {
        self.owner_thread_id
    }

    #[inline]
    pub fn original(&self) -> &Frame {
        &self.original
    }

    #[inline]
    pub fn caller(&self) -> Option<&Frame> {
        self.caller.as_ref()
    }

    #[inline]
    pub fn frames(&self) -> usize {
        self.elements.len()
    }

    #[inline]
    pub fn element(&self, index: usize) -> Option<&VFrameArrayElement> {
        self.elements.get(index)
    }

    #[inline]
    pub fn elements(&self) -> &[VFrameArrayElement] {
        &self.elements
    }

    #[inline]
    pub fn frame_size(&self) -> usize {
        self.frame_size
    }

    #[inline]
    pub fn unpack_kind(&self) -> i32 {
        self.unpack_kind
    }

    #[inline]
    pub fn return_value_bits(&self) -> u64 {
        self.return_value_bits
    }

    #[inline]
    pub fn set_return_value_bits(&mut self, bits: u64) {
        self.return_value_bits = bits;
    }

    /// Materializes the unpacked interpreter frame descriptors (outermost -> innermost)
    /// ready to be pushed onto the interpreter activation stack (`unpack_to_stack`).
    pub fn unpack_to_stack(&self) -> Vec<VFrameArrayElement> {
        self.elements.iter().rev().cloned().collect()
    }
}
