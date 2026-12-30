/*
 * Port of OpenJDK 25 HotSpot metaspace::PrintCLDMetaspaceInfoClosure
 * (share/memory/metaspace/printCLDMetaspaceInfoClosure.hpp / .cpp)
 *
 * CLDClosure that aggregates and formats per-ClassLoaderData Metaspace statistics.
 */

use crate::share::memory::iterator::{CLDClosure, CldPtr, Closure};
use crate::share::memory::metaspace::metaspaceStatistics::ClmsStats;

/// Closure collecting per-CLD Metaspace usage for `VM.metaspace` reporting
/// (HotSpot `PrintCLDMetaspaceInfoClosure`).
#[derive(Debug, Default)]
pub struct PrintCLDMetaspaceInfoClosure {
    pub num_loaders: usize,
    pub num_loaders_without_metaspace: usize,
    pub num_loaders_unloading: usize,
    pub num_classes: usize,
    pub num_classes_shared: usize,
    pub stats_total: ClmsStats,
    pub scale: usize,
    pub do_print: bool,
    pub do_print_classes: bool,
    pub output: String,
}

impl PrintCLDMetaspaceInfoClosure {
    pub fn new(scale: usize, do_print: bool, do_print_classes: bool) -> Self {
        Self {
            scale,
            do_print,
            do_print_classes,
            ..Self::default()
        }
    }

    pub fn record_loader(
        &mut self,
        loader_name: &str,
        stats: Option<&ClmsStats>,
        classes: usize,
        classes_shared: usize,
        unloading: bool,
    ) {
        self.num_loaders += 1;
        if unloading {
            self.num_loaders_unloading += 1;
        }
        self.num_classes += classes;
        self.num_classes_shared += classes_shared;
        match stats {
            Some(s) => {
                self.stats_total.add(s);
                if self.do_print {
                    let totals = s.totals();
                    self.output.push_str(&format!(
                        "{loader_name}: {} chunks, {} words used, {} words committed\n",
                        totals.num, totals.used_words, totals.committed_words
                    ));
                }
            }
            None => {
                self.num_loaders_without_metaspace += 1;
            }
        }
    }
}

impl Closure for PrintCLDMetaspaceInfoClosure {}

impl CLDClosure for PrintCLDMetaspaceInfoClosure {
    fn do_cld(&mut self, _cld: CldPtr) {
        self.num_loaders += 1;
    }
}
