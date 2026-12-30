/*
 * Port of OpenJDK 25 HotSpot LogOutputList
 * (share/logging/logOutputList.hpp / logOutputList.cpp)
 */

/// Per-tag-set list of `(output_name, level)` bindings (`LogOutputList`).
#[derive(Clone, Debug, Default)]
pub struct LogOutputList {
    outputs: Vec<(String, u8)>,
}

impl LogOutputList {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_output_level(&mut self, output_name: &str, level: u8) {
        if let Some(entry) = self.outputs.iter_mut().find(|(n, _)| n == output_name) {
            entry.1 = level;
        } else {
            self.outputs.push((output_name.to_string(), level));
        }
    }

    pub fn remove_output(&mut self, output_name: &str) {
        self.outputs.retain(|(n, _)| n != output_name);
    }

    pub fn is_level_enabled(&self, level: u8) -> bool {
        self.outputs.iter().any(|&(_, l)| level >= l && l > 0)
    }
}
