/*
 * Port of OpenJDK 25 HotSpot MetaspaceDCmd
 * (share/memory/metaspace/metaspaceDCmd.hpp / metaspaceDCmd.cpp)
 *
 * Implements the `VM.metaspace` diagnostic command (`jcmd <pid> VM.metaspace`).
 */

use crate::share::memory::allocation::{G, K, M};
use crate::share::memory::metaspace::metaspaceReporter::{MetaspaceReporter, ReportOptions};

/// Diagnostic command handler for `VM.metaspace` (HotSpot `MetaspaceDCmd`).
#[derive(Clone, Debug, Default)]
pub struct MetaspaceDCmd {
    pub basic: bool,
    pub show_loaders: bool,
    pub show_classes: bool,
    pub by_chunktype: bool,
    pub by_spacetype: bool,
    pub show_vslist: bool,
    pub show_chunkfreelist: bool,
    pub scale: String,
}

impl MetaspaceDCmd {
    pub const fn name() -> &'static str {
        "VM.metaspace"
    }

    pub const fn description() -> &'static str {
        "Prints the statistics for the metaspace"
    }

    pub fn parse_scale(scale: &str) -> usize {
        match scale.to_ascii_lowercase().as_str() {
            "1" | "b" | "bytes" => 1,
            "k" | "kb" => K,
            "m" | "mb" => M,
            "g" | "gb" => G,
            _ => 0,
        }
    }

    pub fn execute(&self) -> String {
        let scale = Self::parse_scale(&self.scale);
        if self.basic {
            return MetaspaceReporter::print_basic_report(scale);
        }
        let opts = ReportOptions {
            show_loaders: self.show_loaders,
            show_classes: self.show_classes,
            show_by_chunktype: self.by_chunktype,
            show_by_spacetype: self.by_spacetype,
            show_vslist: self.show_vslist,
            show_chunkfreelist: self.show_chunkfreelist,
            scale,
        };
        MetaspaceReporter::print_report(opts)
    }
}
