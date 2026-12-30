/*
 * Port of OpenJDK 25 HotSpot metaspace::PrintMetaspaceInfoKlassClosure
 * (share/memory/metaspace/printMetaspaceInfoKlassClosure.hpp / .cpp)
 *
 * KlassClosure that counts and optionally prints loaded classes for a CLD
 * during `VM.metaspace show-classes`.
 */

use crate::share::memory::iterator::{Closure, KlassClosure, KlassPtr};

/// Closure counting and printing Klasses for `VM.metaspace show-classes`
/// (HotSpot `PrintMetaspaceInfoKlassClosure`).
#[derive(Debug, Default)]
pub struct PrintMetaspaceInfoKlassClosure {
    pub num_classes: usize,
    pub num_classes_shared: usize,
    pub do_print: bool,
    pub output: String,
}

impl PrintMetaspaceInfoKlassClosure {
    pub fn new(do_print: bool) -> Self {
        Self {
            num_classes: 0,
            num_classes_shared: 0,
            do_print,
            output: String::new(),
        }
    }

    pub fn record_klass(&mut self, external_name: &str, is_shared: bool) {
        self.num_classes += 1;
        if is_shared {
            self.num_classes_shared += 1;
        }
        if self.do_print {
            if is_shared {
                self.output.push_str(&format!("  {external_name} (shared)\n"));
            } else {
                self.output.push_str(&format!("  {external_name}\n"));
            }
        }
    }
}

impl Closure for PrintMetaspaceInfoKlassClosure {}

impl KlassClosure for PrintMetaspaceInfoKlassClosure {
    fn do_klass(&mut self, _k: KlassPtr) {
        self.num_classes += 1;
    }
}
