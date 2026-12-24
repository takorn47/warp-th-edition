//! Measures the user-perceived characters around a cursor.

use itertools::Itertools as _;
use unicode_segmentation::UnicodeSegmentation as _;

/// Bounds the work done on malformed text with an endless run of combining marks.
const MAX_GRAPHEME_CHARS: usize = 64;

/// Returns the number of `char`s in the grapheme cluster at the start of `chars`, or 0 if `chars`
/// is empty.
pub fn next_grapheme_len(chars: impl Iterator<Item = char>) -> usize {
    let text: String = chars.take(MAX_GRAPHEME_CHARS).collect();
    text.graphemes(true)
        .next()
        .map_or(0, |grapheme| grapheme.chars().count())
}

/// Returns the number of `char`s in the grapheme cluster which ends where `reversed_chars` starts,
/// or 0 if `reversed_chars` is empty.
pub fn previous_grapheme_len(reversed_chars: impl Iterator<Item = char>) -> usize {
    let mut chars = reversed_chars.take(MAX_GRAPHEME_CHARS).collect_vec();
    chars.reverse();
    let text: String = chars.into_iter().collect();
    text.graphemes(true)
        .next_back()
        .map_or(0, |grapheme| grapheme.chars().count())
}

#[cfg(test)]
#[path = "graphemes_tests.rs"]
mod tests;
