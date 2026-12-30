/*
 * Port of OpenJDK 25 HotSpot CompilerDirectives / DirectiveSet / DirectivesStack
 * (share/compiler/compilerDirectives.hpp / compilerDirectives.cpp)
 */

use super::methodMatcher::BasicMatcher;
use std::sync::{Mutex, OnceLock};

/// Per-compiler directive option set (`DirectiveSet`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DirectiveSet {
    pub enable: bool,
    pub exclude: bool,
    pub break_at_execute: bool,
    pub break_at_compile: bool,
    pub log: bool,
    pub print_assembly: bool,
    pub print_inlining: bool,
    pub print_nmethods: bool,
    pub background_compilation: bool,
    pub replay_inline: bool,
    pub dump_replay: bool,
    pub dump_inline: bool,
    pub vectorize: bool,
    pub vectorize_debug: u64,
    pub max_node_limit: i32,
}

impl Default for DirectiveSet {
    fn default() -> Self {
        Self {
            enable: true,
            exclude: false,
            break_at_execute: false,
            break_at_compile: false,
            log: false,
            print_assembly: false,
            print_inlining: false,
            print_nmethods: false,
            background_compilation: true,
            replay_inline: false,
            dump_replay: false,
            dump_inline: false,
            vectorize: false,
            vectorize_debug: 0,
            max_node_limit: 80_000,
        }
    }
}

/// Compiler directive rule matching one or more methods (`CompilerDirectives`).
#[derive(Clone, Debug)]
pub struct CompilerDirectives {
    pub matchers: Vec<BasicMatcher>,
    pub c1_store: DirectiveSet,
    pub c2_store: DirectiveSet,
    pub is_default: bool,
}

impl CompilerDirectives {
    pub fn default_directive() -> Self {
        Self {
            matchers: vec![BasicMatcher::parse("*.*").unwrap()],
            c1_store: DirectiveSet::default(),
            c2_store: DirectiveSet::default(),
            is_default: true,
        }
    }

    pub fn matches(&self, class_name: &str, method_name: &str, sig: &str) -> bool {
        self.matchers
            .iter()
            .any(|m| m.matches(class_name, method_name, sig))
    }
}

static DIRECTIVES_STACK: OnceLock<Mutex<Vec<CompilerDirectives>>> = OnceLock::new();

fn stack() -> &'static Mutex<Vec<CompilerDirectives>> {
    DIRECTIVES_STACK.get_or_init(|| Mutex::new(vec![CompilerDirectives::default_directive()]))
}

/// Global stack of active compiler directives (`DirectivesStack`).
pub struct DirectivesStack;

impl DirectivesStack {
    pub fn push(dir: CompilerDirectives) {
        stack().lock().unwrap().push(dir);
    }

    pub fn pop() -> Option<CompilerDirectives> {
        let mut s = stack().lock().unwrap();
        if s.len() > 1 {
            s.pop()
        } else {
            None
        }
    }

    pub fn depth() -> usize {
        stack().lock().unwrap().len()
    }

    pub fn get_matching_directive(
        class_name: &str,
        method_name: &str,
        sig: &str,
        is_c2: bool,
    ) -> DirectiveSet {
        let s = stack().lock().unwrap();
        for dir in s.iter().rev() {
            if dir.matches(class_name, method_name, sig) {
                return if is_c2 {
                    dir.c2_store.clone()
                } else {
                    dir.c1_store.clone()
                };
            }
        }
        DirectiveSet::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn directives_stack_matches_most_recent_rule() {
        let mut d = CompilerDirectives::default_directive();
        d.is_default = false;
        d.matchers = vec![BasicMatcher::parse("com/example/Foo.bar").unwrap()];
        d.c2_store.exclude = true;
        DirectivesStack::push(d);

        let matched = DirectivesStack::get_matching_directive("com/example/Foo", "bar", "()V", true);
        assert!(matched.exclude);
        let unmatched = DirectivesStack::get_matching_directive("com/example/Other", "baz", "()V", true);
        assert!(!unmatched.exclude);
        let _ = DirectivesStack::pop();
    }
}
