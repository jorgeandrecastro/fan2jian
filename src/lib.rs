//! # fan2jian
//!
//! Blazing-fast **Traditional Chinese (繁体) → Simplified Chinese (简体)** converter,
//! with zero dependencies.
//!
//! * OpenCC tables (`TSCharacters` + `TSPhrases`) compiled into the binary by `build.rs`.
//! * Characters: two-level page table, O(1) access, no hashing.
//! * Phrases: longest match first (handles context-dependent cases).
//! * Zero-copy: if the text contains nothing to convert, [`convert`] returns a `Cow::Borrowed`.
//!
//! ```
//! let t = "企畫 計畫 企劃 計劃 畫圖 畫畫";
//! assert_eq!(fan2jian::convert(t), "企划 计划 企划 计划 画图 画画");
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::borrow::Cow;

#[allow(clippy::unreadable_literal)]
mod tables {
    include!(concat!(env!("OUT_DIR"), "/tables.rs"));
}
use tables::{CHAR1, CHAR2, GROUP_RANGES, HEAD1, HEAD2, PAGE_BITS, PHRASES};

const PAGE_MASK: u32 = (1 << PAGE_BITS) - 1;

/// O(1) lookup in a two-level table. Returns 0 if absent.
#[inline(always)]
fn lookup(stage1: &[u16], stage2: &[u32], cp: u32) -> u32 {
    match stage1.get((cp >> PAGE_BITS) as usize) {
        Some(&page) => stage2[((page as usize) << PAGE_BITS) | (cp & PAGE_MASK) as usize],
        None => 0,
    }
}

/// Result of a match at a given position.
enum Hit {
    Char(char),
    Phrase(&'static str),
}

/// Attempts a conversion at the start of `rest` (whose first character is `c`, non-ASCII).
#[inline]
fn convert_at(rest: &str, c: char) -> Option<(Hit, usize)> {
    let cp = c as u32;

    let group = lookup(&HEAD1, &HEAD2, cp);
    if group != 0 {
        let (start, end) = GROUP_RANGES[group as usize - 1];
        for &(from, to) in &PHRASES[start as usize..end as usize] {
            if rest.starts_with(from) {
                return Some((Hit::Phrase(to), from.len()));
            }
        }
    }

    let simp = lookup(&CHAR1, &CHAR2, cp);
    if simp != 0 {
        return Some((Hit::Char(char::from_u32(simp)?), c.len_utf8()));
    }
    None
}

/// Iterator over the positions (in bytes) to rewrite.
struct Hits<'a> {
    input: &'a str,
    pos: usize,
}

impl Iterator for Hits<'_> {
    /// (start, match, consumed length in bytes)
    type Item = (usize, Hit, usize);

    fn next(&mut self) -> Option<Self::Item> {
        let bytes = self.input.as_bytes();
        while self.pos < bytes.len() {
            // Fast path: ASCII is never converted.
            if bytes[self.pos] < 0x80 {
                self.pos += 1;
                continue;
            }
            let rest = &self.input[self.pos..];
            let c = rest.chars().next()?;
            match convert_at(rest, c) {
                Some((hit, consumed)) => {
                    let start = self.pos;
                    self.pos += consumed;
                    return Some((start, hit, consumed));
                }
                None => self.pos += c.len_utf8(),
            }
        }
        None
    }
}

#[inline]
fn hits(input: &str) -> Hits<'_> {
    Hits { input, pos: 0 }
}

#[inline]
fn write_hit(out: &mut String, hit: &Hit) {
    match hit {
        Hit::Char(c) => out.push(*c),
        Hit::Phrase(to) => out.push_str(to),
    }
}

/// Converts `input` to Simplified Chinese.
///
/// Returns `Cow::Borrowed(input)` (no allocation) if there is nothing to convert.
///
/// ```
/// use std::borrow::Cow;
/// assert!(matches!(fan2jian::convert("hello 你好"), Cow::Borrowed(_)));
/// assert_eq!(fan2jian::convert("頭髮"), "头发");
/// ```
pub fn convert(input: &str) -> Cow<'_, str> {
    let mut it = hits(input);
    let Some(first) = it.next() else {
        return Cow::Borrowed(input);
    };
    let mut out = String::with_capacity(input.len());
    let mut copied = 0;
    for (start, hit, consumed) in std::iter::once(first).chain(it) {
        out.push_str(&input[copied..start]);
        write_hit(&mut out, &hit);
        copied = start + consumed;
    }
    out.push_str(&input[copied..]);
    Cow::Owned(out)
}

/// Converts `input` and **appends** the result to `out` (buffer reuse, no allocation
/// if `out` already has the capacity).
///
/// ```
/// let mut buf = String::new();
/// fan2jian::convert_into("計劃", &mut buf);
/// assert_eq!(buf, "计划");
/// ```
pub fn convert_into(input: &str, out: &mut String) {
    out.reserve(input.len());
    let mut copied = 0;
    for (start, hit, consumed) in hits(input) {
        out.push_str(&input[copied..start]);
        write_hit(out, &hit);
        copied = start + consumed;
    }
    out.push_str(&input[copied..]);
}

/// Converts `s` in place. Only reallocates if the text changes.
///
/// ```
/// let mut s = String::from("畫圖");
/// fan2jian::convert_in_place(&mut s);
/// assert_eq!(s, "画图");
/// ```
pub fn convert_in_place(s: &mut String) {
    let new = match convert(s) {
        Cow::Owned(o) => Some(o),
        Cow::Borrowed(_) => None,
    };
    if let Some(o) = new {
        *s = o;
    }
}

/// Converts a single isolated character (out of context). Returns `c` if it has no simplified form.
///
/// ```
/// assert_eq!(fan2jian::convert_char('畫'), '画');
/// assert_eq!(fan2jian::convert_char('a'), 'a');
/// ```
#[inline]
pub fn convert_char(c: char) -> char {
    match lookup(&CHAR1, &CHAR2, c as u32) {
        0 => c,
        s => char::from_u32(s).unwrap_or(c),
    }
}

/// `true` if `input` contains at least one element that would be changed by [`convert`].
///
/// ```
/// assert!(fan2jian::contains_traditional("計劃"));
/// assert!(!fan2jian::contains_traditional("计划 plan"));
/// ```
pub fn contains_traditional(input: &str) -> bool {
    hits(input).next().is_some()
}
