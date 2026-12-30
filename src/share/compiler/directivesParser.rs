/*
 * Port of OpenJDK 25 HotSpot DirectivesParser
 * (share/compiler/directivesParser.hpp / directivesParser.cpp)
 */

use super::compilerDirectives::{CompilerDirectives, DirectivesStack};
use super::methodMatcher::BasicMatcher;

/// Parser for `-XX:CompilerDirectivesFile` / `jcmd Compiler.directives_add` directives.
pub struct DirectivesParser;

impl DirectivesParser {
    /// Parse a lightweight key-value / JSON-like directive block and push onto `DirectivesStack`.
    pub fn parse_string(input: &str) -> Result<usize, String> {
        let mut pushed = 0usize;
        let mut current = CompilerDirectives::default_directive();
        current.is_default = false;
        current.matchers.clear();

        for raw_line in input.lines() {
            let line = raw_line.trim().trim_end_matches(',');
            if line.is_empty() || line.starts_with("//") || line == "[" || line == "]" || line == "{" {
                continue;
            }
            if line == "}" {
                if !current.matchers.is_empty() {
                    DirectivesStack::push(current.clone());
                    pushed += 1;
                }
                current = CompilerDirectives::default_directive();
                current.is_default = false;
                current.matchers.clear();
                continue;
            }
            if let Some((k, v)) = line.split_once(':') {
                let key = k.trim().trim_matches('"');
                let val = v.trim().trim_matches('"');
                match key {
                    "match" => {
                        current.matchers.push(BasicMatcher::parse(val)?);
                    }
                    "Exclude" => {
                        let b = val == "true";
                        current.c1_store.exclude = b;
                        current.c2_store.exclude = b;
                    }
                    "PrintAssembly" => {
                        let b = val == "true";
                        current.c1_store.print_assembly = b;
                        current.c2_store.print_assembly = b;
                    }
                    "PrintInlining" => {
                        let b = val == "true";
                        current.c1_store.print_inlining = b;
                        current.c2_store.print_inlining = b;
                    }
                    "Log" => {
                        let b = val == "true";
                        current.c1_store.log = b;
                        current.c2_store.log = b;
                    }
                    _ => {}
                }
            }
        }
        if !current.matchers.is_empty() {
            DirectivesStack::push(current);
            pushed += 1;
        }
        Ok(pushed)
    }
}
