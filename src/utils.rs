use crate::constants::{is_prefix, is_root, is_standalone, is_suffix};
use bitflags::bitflags;
use std::ops::Add;

pub struct GrowingString<'a> {
    string: &'a str,
    chars: std::str::CharIndices<'a>,
}

impl<'a> Iterator for GrowingString<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<Self::Item> {
        let (index, ch) = self.chars.next()?;
        let end = index + ch.len_utf8();

        Some(&self.string[..end])
    }
}

pub fn growing_string(string: &str) -> GrowingString<'_> {
    GrowingString {
        string,
        chars: string.char_indices(),
    }
}

bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct WordPartFlags: u16 {
        const NONE = 0;

        const PREFIX = 1 << 0;
        const ROOT = 1 << 1;
        const SUFFIX = 1 << 2;
        const FULL_WORD = 1 << 3;

        const POS = 1 << 4;  // Part of speech
        const NUMBER = 1 << 5;
        const NAME = 1 << 6;

        const CORRELATIVE_START = 1 << 7;
        const CORRELATIVE_END = 1 << 8;
    }
}

#[derive(Debug, Clone)]
pub struct WordPart {
    pub flags: WordPartFlags,
    /// Inclusive character offsets (Unicode scalar values), not UTF-8 byte offsets.
    pub start: usize,
    pub end: usize,
}

#[derive(Debug, Clone)]
pub struct Word {
    pub original: String,
    pub parts: Vec<WordPart>,
}

impl Add for Word {
    type Output = Word;

    fn add(self, other: Self) -> Self::Output {
        let offset = self.original.chars().count();
        let mut parts = self.parts;
        parts.extend(other.parts.into_iter().map(|mut part| {
            part.start += offset;
            part.end += offset;
            part
        }));

        Word {
            original: self.original + &other.original,
            parts,
        }
    }
}

pub fn is_in(word: &str, suffix: bool, prefix: bool, root: bool, full_word: bool) -> WordPartFlags {
    let mut result = WordPartFlags::NONE;

    if suffix && is_suffix(word) {
        result |= WordPartFlags::SUFFIX;
    }

    if prefix && is_prefix(word) {
        result |= WordPartFlags::PREFIX;
    }

    if full_word && is_standalone(word) {
        result |= WordPartFlags::FULL_WORD;
    }

    if root && is_root(word) {
        result |= WordPartFlags::ROOT;
    }

    result
}

pub const ESPERANTO_SPLIT_WORDS: &str = r"\p{L}[\p{L}0-9\-]*'?|[0-9]+(?:-?aj?n?)?";
