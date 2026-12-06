include!(concat!(env!("OUT_DIR"), "/lists.rs"));

const WORD_ENDS: &[&str] = &[
    "e", "en", "a", "an", "ajn", "aj", "o", "on", "ojn", "oj", "as", "os", "is", "us", "u", "i",
    "'",
];

const CORRELATIVE_STARTS: &[&str] = &["ki", "ti", "i", "ĉi", "neni"];

const CORRELATIVE_ENDS: &[&str] = &[
    "o", "on", "oj", "ojn", "u", "un", "uj", "ujn", "a", "an", "aj", "ajn", "e", "en", "am", "el",
    "es", "om", "al",
];

const INTERFIXES: &[&str] = &["o", "i", "a", "e", "-"];

const PERSONAL_PRONOUNS: &[&str] = &["mi", "vi", "ŝi", "li", "ĝi", "oni", "ri", "ni", "ili", "si"];

const NUMBER_SUFFIXES: &[&str] = &["a", "an", "-a", "-an", "aj", "ajn", "-aj", "-ajn", ""];

pub fn is_word_end(word: &str) -> bool {
    WORD_ENDS.contains(&word)
}

pub fn is_correlative_start(word: &str) -> bool {
    CORRELATIVE_STARTS.contains(&word)
}

pub fn is_correlative_end(word: &str) -> bool {
    CORRELATIVE_ENDS.contains(&word)
}

pub fn is_interfix(word: &str) -> bool {
    INTERFIXES.contains(&word)
}

pub fn is_personal_pronoun(word: &str) -> bool {
    PERSONAL_PRONOUNS.contains(&word)
}

pub fn is_number_suffix(word: &str) -> bool {
    NUMBER_SUFFIXES.contains(&word)
}

pub fn is_country(word: &str) -> bool {
    COUNTRIES.contains(word)
}

pub fn is_prefix(word: &str) -> bool {
    PREFIXES.contains(word)
}

pub fn is_suffix(word: &str) -> bool {
    SUFFIXES.contains(word)
}

pub fn is_root(word: &str) -> bool {
    ROOTS.contains(word) || is_suffix(word) || is_prefix(word) || is_country(word)
}

pub fn is_standalone(word: &str) -> bool {
    FULL_WORDS.contains(word)
}

pub fn is_name(word: &str) -> bool {
    NAMES.contains(word)
}
