/*
 * Port of OpenJDK 25 HotSpot MetaspaceUtils
 * (share/memory/metaspaceUtils.hpp)
 *
 * Public query and reporting facade for Metaspace reserved/committed/used
 * metrics across class and non-class spaces.
 */

use crate::share::memory::allocation::BYTES_PER_WORD;
use crate::share::memory::metaspace::metaspaceReporter::MetaspaceReporter;
use crate::share::memory::metaspace::runningCounters::RunningCounters;
use crate::share::memory::metaspaceStats::{MetaspaceCombinedStats, MetaspaceStats};

/// Metadata space discriminator (HotSpot `Metaspace::MetadataType`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MetadataType {
    #[default]
    NonClassType,
    ClassType,
}

/// Static query utilities for Metaspace usage and reporting (HotSpot `MetaspaceUtils`).
pub struct MetaspaceUtils;

impl MetaspaceUtils {
    #[inline]
    pub fn reserved_words() -> usize {
        RunningCounters::reserved_words()
    }

    #[inline]
    pub fn reserved_words_for(mdtype: MetadataType) -> usize {
        match mdtype {
            MetadataType::NonClassType => RunningCounters::reserved_words_nonclass(),
            MetadataType::ClassType => RunningCounters::reserved_words_class(),
        }
    }

    #[inline]
    pub fn reserved_bytes() -> usize {
        Self::reserved_words() * BYTES_PER_WORD
    }

    #[inline]
    pub fn reserved_bytes_for(mdtype: MetadataType) -> usize {
        Self::reserved_words_for(mdtype) * BYTES_PER_WORD
    }

    #[inline]
    pub fn committed_words() -> usize {
        RunningCounters::committed_words()
    }

    #[inline]
    pub fn committed_words_for(mdtype: MetadataType) -> usize {
        match mdtype {
            MetadataType::NonClassType => RunningCounters::committed_words_nonclass(),
            MetadataType::ClassType => RunningCounters::committed_words_class(),
        }
    }

    #[inline]
    pub fn committed_bytes() -> usize {
        Self::committed_words() * BYTES_PER_WORD
    }

    #[inline]
    pub fn committed_bytes_for(mdtype: MetadataType) -> usize {
        Self::committed_words_for(mdtype) * BYTES_PER_WORD
    }

    #[inline]
    pub fn used_words() -> usize {
        RunningCounters::used_words()
    }

    #[inline]
    pub fn used_words_for(mdtype: MetadataType) -> usize {
        match mdtype {
            MetadataType::NonClassType => RunningCounters::used_words_nonclass(),
            MetadataType::ClassType => RunningCounters::used_words_class(),
        }
    }

    #[inline]
    pub fn used_bytes() -> usize {
        Self::used_words() * BYTES_PER_WORD
    }

    #[inline]
    pub fn used_bytes_for(mdtype: MetadataType) -> usize {
        Self::used_words_for(mdtype) * BYTES_PER_WORD
    }

    pub fn get_statistics(mdtype: MetadataType) -> MetaspaceStats {
        MetaspaceStats::new(
            Self::reserved_bytes_for(mdtype),
            Self::committed_bytes_for(mdtype),
            Self::used_bytes_for(mdtype),
        )
    }

    pub fn get_combined_statistics() -> MetaspaceCombinedStats {
        MetaspaceCombinedStats::new(
            Self::get_statistics(MetadataType::NonClassType),
            Self::get_statistics(MetadataType::ClassType),
        )
    }

    pub fn print_basic_report(scale: usize) -> String {
        MetaspaceReporter::print_basic_report(scale)
    }

    pub fn print_on() -> String {
        let stats = Self::get_combined_statistics();
        format!(
            " Metaspace       used {}K, committed {}K, reserved {}K\n  class space    used {}K, committed {}K, reserved {}K",
            stats.used() / 1024,
            stats.committed() / 1024,
            stats.reserved() / 1024,
            stats.class_space_stats().used() / 1024,
            stats.class_space_stats().committed() / 1024,
            stats.class_space_stats().reserved() / 1024,
        )
    }
}
