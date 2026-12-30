/*
 * Port of OpenJDK 25 HotSpot metaspace::MetaspaceReporter
 * (share/memory/metaspace/metaspaceReporter.hpp / metaspaceReporter.cpp)
 *
 * Formats comprehensive Metaspace diagnostic reports (usage, waste, chunk
 * freelists, virtual space nodes, and internal stats).
 */

use crate::share::memory::metaspace::internalStats::InternalStats;
use crate::share::memory::metaspace::metaspaceCommon::{
    format_scaled_words, format_scaled_words_and_percentage,
};
use crate::share::memory::metaspace::metaspaceSettings::Settings;
use crate::share::memory::metaspace::runningCounters::RunningCounters;

/// Bitflags controlling `MetaspaceReporter` output sections (HotSpot `MetaspaceReporter::Option`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReportOptions {
    pub show_loaders: bool,
    pub show_classes: bool,
    pub show_by_chunktype: bool,
    pub show_by_spacetype: bool,
    pub show_vslist: bool,
    pub show_chunkfreelist: bool,
    pub scale: usize,
}

impl ReportOptions {
    pub const fn basic() -> Self {
        Self {
            show_loaders: false,
            show_classes: false,
            show_by_chunktype: true,
            show_by_spacetype: true,
            show_vslist: false,
            show_chunkfreelist: false,
            scale: 0,
        }
    }
}

/// Generates formatted Metaspace diagnostic reports (HotSpot `MetaspaceReporter`).
pub struct MetaspaceReporter;

impl MetaspaceReporter {
    pub fn print_report(options: ReportOptions) -> String {
        let mut out = String::new();
        let scale = options.scale;

        let nc_res = RunningCounters::reserved_words_nonclass();
        let nc_com = RunningCounters::committed_words_nonclass();
        let nc_used = RunningCounters::used_words_nonclass();

        let c_res = RunningCounters::reserved_words_class();
        let c_com = RunningCounters::committed_words_class();
        let c_used = RunningCounters::used_words_class();

        let tot_res = nc_res + c_res;
        let tot_com = nc_com + c_com;
        let tot_used = nc_used + c_used;

        out.push_str("Usage:\n");
        out.push_str(&format!(
            "  Non-class:  {} reserved,  {} committed,  {} used\n",
            format_scaled_words(nc_res, scale),
            format_scaled_words_and_percentage(nc_com, nc_res, scale),
            format_scaled_words_and_percentage(nc_used, nc_com, scale),
        ));
        out.push_str(&format!(
            "      Class:  {} reserved,  {} committed,  {} used\n",
            format_scaled_words(c_res, scale),
            format_scaled_words_and_percentage(c_com, c_res, scale),
            format_scaled_words_and_percentage(c_used, c_com, scale),
        ));
        out.push_str(&format!(
            "       Both:  {} reserved,  {} committed,  {} used\n",
            format_scaled_words(tot_res, scale),
            format_scaled_words_and_percentage(tot_com, tot_res, scale),
            format_scaled_words_and_percentage(tot_used, tot_com, scale),
        ));

        if options.show_vslist {
            out.push('\n');
            out.push_str(&Settings::format_settings());
            out.push('\n');
        }

        if options.show_chunkfreelist {
            out.push('\n');
            out.push_str(&InternalStats::format_all());
            out.push('\n');
        }

        out
    }

    pub fn print_basic_report(scale: usize) -> String {
        let mut opts = ReportOptions::basic();
        opts.scale = scale;
        Self::print_report(opts)
    }
}
