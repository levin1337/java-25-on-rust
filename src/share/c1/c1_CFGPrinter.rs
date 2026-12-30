/*
 * Port of OpenJDK 25 HotSpot c1_CFGPrinter
 * (share/c1/c1_CFGPrinter.hpp / c1_CFGPrinter.cpp)
 */

/// C1Visualizer CFG dump formatter (`CFGPrinter`).
#[derive(Clone, Debug, Default)]
pub struct CFGPrinter {
    out: String,
}

impl CFGPrinter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn print_compilation(&mut self, method_name: &str) {
        self.out.push_str(&format!("begin_compilation\n  name \"{method_name}\"\nend_compilation\n"));
    }

    pub fn print_cfg(&mut self, phase_name: &str, blocks: &[(usize, Vec<usize>)]) {
        self.out.push_str(&format!("begin_cfg\n  name \"{phase_name}\"\n"));
        for (id, succs) in blocks {
            self.out.push_str(&format!("  begin_block\n    name \"B{id}\"\n    successors"));
            for s in succs {
                self.out.push_str(&format!(" \"B{s}\""));
            }
            self.out.push_str("\n  end_block\n");
        }
        self.out.push_str("end_cfg\n");
    }

    pub fn output(&self) -> &str {
        &self.out
    }
}
