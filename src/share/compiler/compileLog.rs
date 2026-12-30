/*
 * Port of OpenJDK 25 HotSpot CompileLog
 * (share/compiler/compileLog.hpp / compileLog.cpp)
 *
 * XML compilation log writer (`-XX:+LogCompilation`).
 */

/// Per-compiler-thread XML log buffer (`CompileLog`).
#[derive(Clone, Debug, Default)]
pub struct CompileLog {
    file_name: String,
    buffer: String,
    identities: Vec<String>,
}

impl CompileLog {
    pub fn new(file_name: impl Into<String>) -> Self {
        Self {
            file_name: file_name.into(),
            buffer: String::new(),
            identities: Vec::new(),
        }
    }

    pub fn file_name(&self) -> &str {
        &self.file_name
    }

    pub fn identify(&mut self, name: &str) -> usize {
        if let Some(pos) = self.identities.iter().position(|s| s == name) {
            return pos + 1;
        }
        self.identities.push(name.to_string());
        self.identities.len()
    }

    pub fn begin_elem(&mut self, tag: &str, attrs: &str) {
        if attrs.is_empty() {
            self.buffer.push_str(&format!("<{tag}>\n"));
        } else {
            self.buffer.push_str(&format!("<{tag} {attrs}>\n"));
        }
    }

    pub fn end_elem(&mut self, tag: &str) {
        self.buffer.push_str(&format!("</{tag}>\n"));
    }

    pub fn elem(&mut self, tag: &str, attrs: &str) {
        self.buffer.push_str(&format!("<{tag} {attrs}/>\n"));
    }

    pub fn contents(&self) -> &str {
        &self.buffer
    }
}
