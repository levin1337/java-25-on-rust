/*
 * Port of OpenJDK 25 HotSpot ClassListWriter
 * (share/cds/classListWriter.hpp / classListWriter.cpp)
 */

/// Writes `-XX:DumpLoadedClassList` entries (`ClassListWriter`).
#[derive(Clone, Debug, Default)]
pub struct ClassListWriter {
    lines: Vec<String>,
}

impl ClassListWriter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn write_class(&mut self, class_name: &str, id: Option<i32>) {
        if let Some(i) = id {
            self.lines.push(format!("{class_name} id: {i}"));
        } else {
            self.lines.push(class_name.to_string());
        }
    }

    pub fn write_lambda_form_invoker(&mut self, spec: &str) {
        self.lines.push(format!("@lambda-form-invoker {spec}"));
    }

    pub fn finish(&self) -> String {
        self.lines.join("\n")
    }
}
