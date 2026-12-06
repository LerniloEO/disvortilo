use crate::{Word, WordPartFlags, parse_detailed, rank};
use std::collections::HashSet;
use std::io::ErrorKind;

fn morpheme_to_tag(morpheme: WordPartFlags) -> Option<&'static str> {
    if morpheme.intersects(WordPartFlags::PREFIX | WordPartFlags::SUFFIX | WordPartFlags::ROOT) {
        return Some("root:");
    }

    match morpheme {
        WordPartFlags::POS => Some("pos:"),
        WordPartFlags::FULL_WORD => Some("full_word:"),
        WordPartFlags::NUMBER => Some("number:"),
        WordPartFlags::NAME => Some("name:"),
        WordPartFlags::CORRELATIVE_START => Some("correlative_start:"),
        WordPartFlags::CORRELATIVE_END => Some("correlative_end:"),
        _ => None,
    }
}

fn tags_from_word(word: Word, tags: &mut HashSet<String>) {
    let chars: Vec<char> = word.original.chars().collect();

    for part in word.parts {
        if let Some(tag) = morpheme_to_tag(part.flags) {
            let morpheme: String = chars[part.start..=part.end].iter().collect();
            tags.insert(format!("{tag}{morpheme}"));
        }
    }
}

pub fn get_tags_from_words(words: Vec<&str>) -> Result<HashSet<String>, ErrorKind> {
    let mut tags = HashSet::new();

    for word in words {
        let options = parse_detailed(word)?;
        let best = rank(options, Some(1))
            .into_iter()
            .next()
            .ok_or(ErrorKind::InvalidInput)?;
        tags_from_word(best, &mut tags);
    }

    Ok(tags)
}
