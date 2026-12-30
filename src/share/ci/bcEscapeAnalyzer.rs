/*
 * Port of OpenJDK 25 HotSpot BCEscapeAnalyzer
 * (share/ci/bcEscapeAnalyzer.hpp / bcEscapeAnalyzer.cpp)
 *
 * Bytecode-level escape analysis for C2 inlining & scalar replacement.
 */

/// Escape state for a method argument or newly allocated object (`BCEscapeAnalyzer`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum EscapeState {
    NoEscape = 0,
    ArgEscape = 1,
    GlobalEscape = 2,
}

/// Port of HotSpot `BCEscapeAnalyzer`.
#[derive(Clone, Debug)]
pub struct BCEscapeAnalyzer {
    arg_size: usize,
    arg_local: Vec<bool>,
    arg_stack: Vec<bool>,
    arg_returned: Vec<bool>,
    return_local: bool,
    return_allocated: bool,
    has_dependencies: bool,
}

impl BCEscapeAnalyzer {
    pub fn new(arg_size: usize) -> Self {
        Self {
            arg_size,
            arg_local: vec![true; arg_size],
            arg_stack: vec![true; arg_size],
            arg_returned: vec![false; arg_size],
            return_local: true,
            return_allocated: false,
            has_dependencies: false,
        }
    }

    pub fn set_global_escape(&mut self, arg_idx: usize) {
        if arg_idx < self.arg_size {
            self.arg_local[arg_idx] = false;
            self.arg_stack[arg_idx] = false;
        }
    }

    pub fn set_arg_stack_escape(&mut self, arg_idx: usize) {
        if arg_idx < self.arg_size {
            self.arg_local[arg_idx] = false;
        }
    }

    pub fn set_arg_returned(&mut self, arg_idx: usize) {
        if arg_idx < self.arg_size {
            self.arg_returned[arg_idx] = true;
            self.return_local = false;
        }
    }

    pub fn is_arg_local(&self, arg_idx: usize) -> bool {
        self.arg_local.get(arg_idx).copied().unwrap_or(false)
    }

    pub fn is_arg_stack(&self, arg_idx: usize) -> bool {
        self.arg_stack.get(arg_idx).copied().unwrap_or(false)
    }

    pub fn is_arg_returned(&self, arg_idx: usize) -> bool {
        self.arg_returned.get(arg_idx).copied().unwrap_or(false)
    }

    pub fn arg_escape_state(&self, arg_idx: usize) -> EscapeState {
        if self.is_arg_local(arg_idx) {
            EscapeState::NoEscape
        } else if self.is_arg_stack(arg_idx) {
            EscapeState::ArgEscape
        } else {
            EscapeState::GlobalEscape
        }
    }

    pub fn is_return_local(&self) -> bool {
        self.return_local
    }

    pub fn is_return_allocated(&self) -> bool {
        self.return_allocated
    }

    pub fn set_return_allocated(&mut self, val: bool) {
        self.return_allocated = val;
    }

    pub fn has_dependencies(&self) -> bool {
        self.has_dependencies
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bc_escape_analyzer_tracks_arg_states() {
        let mut ea = BCEscapeAnalyzer::new(3);
        ea.set_arg_stack_escape(1);
        ea.set_global_escape(2);
        assert_eq!(ea.arg_escape_state(0), EscapeState::NoEscape);
        assert_eq!(ea.arg_escape_state(1), EscapeState::ArgEscape);
        assert_eq!(ea.arg_escape_state(2), EscapeState::GlobalEscape);
    }
}
