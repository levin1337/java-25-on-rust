/*
 * Port of OpenJDK 25 HotSpot metaspaceCommon
 * (share/memory/metaspace/metaspaceCommon.hpp / metaspaceCommon.cpp)
 *
 * Alignment constants and human-readable formatting helpers for Metaspace.
 */

use crate::share::memory::allocation::{align_up, BYTES_PER_WORD, G, K, M};

/// Metaspace allocations are always 64-bit (8-byte) aligned.
pub const ALLOCATION_ALIGNMENT_BYTE_SIZE: usize = 8;

/// Alignment in MetaWords (1 on 64-bit, 2 on 32-bit).
pub const ALLOCATION_ALIGNMENT_WORD_SIZE: usize =
    ALLOCATION_ALIGNMENT_BYTE_SIZE / BYTES_PER_WORD;

/// Returns the raw word size allocated for a requested net word size.
#[inline]
pub const fn get_raw_word_size_for_requested_word_size(word_size: usize) -> usize {
    if ALLOCATION_ALIGNMENT_WORD_SIZE <= 1 {
        word_size
    } else {
        align_up(word_size, ALLOCATION_ALIGNMENT_WORD_SIZE)
    }
}

/// Formats a byte size in human-readable form (B / KB / MB / GB).
/// If `scale` is 0, picks the best unit dynamically; otherwise uses `scale` (1, K, M, G).
pub fn format_human_readable_size(byte_size: usize, scale: usize) -> String {
    let chosen_scale = if scale == 0 {
        if byte_size >= G {
            G
        } else if byte_size >= M {
            M
        } else if byte_size >= K {
            K
        } else {
            1
        }
    } else {
        scale
    };

    match chosen_scale {
        s if s >= G => format!("{:.2} GB", (byte_size as f64) / (G as f64)),
        s if s >= M => format!("{:.2} MB", (byte_size as f64) / (M as f64)),
        s if s >= K => format!("{:.2} KB", (byte_size as f64) / (K as f64)),
        _ => format!("{byte_size} bytes"),
    }
}

/// Formats a word count scaled into human-readable bytes.
pub fn format_scaled_words(word_size: usize, scale: usize) -> String {
    format_human_readable_size(word_size.saturating_mul(BYTES_PER_WORD), scale)
}

/// Formats a percentage (`<1%` for tiny non-zero, `>100%` for overflow).
pub fn format_percentage(total: usize, part: usize) -> String {
    if total == 0 {
        return "?".to_string();
    }
    if part == 0 {
        return "0%".to_string();
    }
    if part == total {
        return "100%".to_string();
    }
    if part > total {
        return ">100%".to_string();
    }
    let pct = (part as f64) * 100.0 / (total as f64);
    if pct < 1.0 {
        "<1%".to_string()
    } else {
        format!("{:.0}%", pct)
    }
}

/// Formats scaled words alongside a percentage of `compare_word_size`.
pub fn format_scaled_words_and_percentage(
    word_size: usize,
    compare_word_size: usize,
    scale: usize,
) -> String {
    format!(
        "{} ({})",
        format_scaled_words(word_size, scale),
        format_percentage(compare_word_size, word_size)
    )
}

#[inline]
pub const fn classes_plural(num: usize) -> &'static str {
    if num == 1 { "class" } else { "classes" }
}

#[inline]
pub const fn loaders_plural(num: usize) -> &'static str {
    if num == 1 { "loader" } else { "loaders" }
}

pub fn format_number_of_classes(classes: usize, classes_shared: usize) -> String {
    if classes_shared > 0 {
        format!(
            "{classes} {} ({classes_shared} shared)",
            classes_plural(classes)
        )
    } else {
        format!("{classes} {}", classes_plural(classes))
    }
}
