use crate::constants::{
    is_correlative_end, is_correlative_start, is_country, is_interfix, is_name, is_number_suffix,
    is_personal_pronoun, is_standalone, is_word_end,
};
use crate::utils::{Word, WordPart, WordPartFlags};
use crate::utils::{growing_string, is_in};
use std::cmp::Reverse;
use std::io::ErrorKind;

fn char_index(word: &str, byte_index: usize) -> usize {
    word[..byte_index].chars().count()
}

fn parse_allow_remaining_pos(word: &str, flags: WordPartFlags, suffix_len: usize) -> Word {
    let suffix_start = word.len() - suffix_len;
    let mut parts = Vec::new();

    if suffix_start != 0 {
        parts.push(WordPart {
            flags,
            start: 0,
            end: char_index(word, suffix_start) - 1,
        });
    }

    if suffix_len != 0 {
        parts.push(WordPart {
            flags: WordPartFlags::POS,
            start: char_index(word, suffix_start),
            end: word.chars().count() - 1,
        });
    }

    Word {
        original: word.to_string(),
        parts,
    }
}

fn parse_correlative(word: &str, allow_remaining: Option<bool>) -> Result<Vec<Word>, ErrorKind> {
    if word.is_empty() {
        return Err(ErrorKind::InvalidInput);
    }

    let prefix_len = growing_string(word)
        .find_map(|part| is_correlative_start(part).then_some(part.len()))
        .ok_or(ErrorKind::InvalidInput)?;

    let mut possible_suffix_lens: Vec<usize> = growing_string(&word[prefix_len..])
        .filter_map(|part| is_correlative_end(part).then_some(part.len()))
        .collect();

    // Remove any option which does not cover the whole word
    if !allow_remaining.unwrap_or(false) {
        possible_suffix_lens = possible_suffix_lens
            .iter()
            .filter_map(|len| (prefix_len + len == word.len()).then_some(*len))
            .collect();
    }

    if possible_suffix_lens.is_empty() {
        return Err(ErrorKind::InvalidInput);
    }

    Ok(possible_suffix_lens
        .iter()
        .map(|suffix_len| Word {
            original: word.to_string(),
            parts: vec![
                WordPart {
                    flags: WordPartFlags::CORRELATIVE_START,
                    start: 0,
                    end: char_index(word, prefix_len) - 1,
                },
                WordPart {
                    flags: WordPartFlags::CORRELATIVE_END,
                    start: char_index(word, prefix_len),
                    end: char_index(word, prefix_len + *suffix_len) - 1,
                },
            ],
        })
        .collect::<Vec<_>>())
}

fn parse_number(word: &str) -> Result<Vec<Word>, ErrorKind> {
    if word.is_empty() {
        return Err(ErrorKind::InvalidInput);
    }

    let possible_starts: Vec<usize> = growing_string(word)
        .filter_map(|part| part.chars().all(char::is_numeric).then_some(part.len()))
        .collect();

    if possible_starts.is_empty() {
        return Err(ErrorKind::InvalidInput);
    }

    let suffix_len = possible_starts
        .iter()
        .rev()
        .find_map(|number_len| {
            is_number_suffix(&word[*number_len..]).then_some(word.len() - number_len)
        })
        .ok_or(ErrorKind::InvalidInput)?;

    let suffix_start = word.len() - suffix_len;
    let pos_start = if word[suffix_start..].starts_with('-') {
        suffix_start + 1
    } else {
        suffix_start
    };
    let mut parts = Vec::new();
    if suffix_start != 0 {
        parts.push(WordPart {
            flags: WordPartFlags::NUMBER,
            start: 0,
            end: char_index(word, suffix_start) - 1,
        });
    }
    if pos_start != word.len() {
        parts.push(WordPart {
            flags: WordPartFlags::POS,
            start: char_index(word, pos_start),
            end: word.chars().count() - 1,
        });
    }

    Ok(vec![Word {
        original: word.to_string(),
        parts,
    }])
}

fn parse_name(word: &str) -> Result<Vec<Word>, ErrorKind> {
    if word.is_empty() {
        return Err(ErrorKind::InvalidInput);
    }

    let mut valid = Vec::new();
    for part in growing_string(word) {
        let remaining = &word[part.len()..];
        let suffix = if let Some(after_suffix) = remaining.strip_prefix("ĉj") {
            Some(("ĉj", after_suffix))
        } else {
            remaining
                .strip_prefix("nj")
                .map(|after_suffix| ("nj", after_suffix))
        };

        if let Some((suffix, _)) = suffix.filter(|(_, rest)| is_word_end(rest)) {
            let name_end = part.chars().count();
            let suffix_end = name_end + suffix.chars().count();
            let parts = vec![
                WordPart {
                    flags: WordPartFlags::NAME,
                    start: 0,
                    end: name_end - 1,
                },
                WordPart {
                    flags: WordPartFlags::SUFFIX,
                    start: name_end,
                    end: suffix_end - 1,
                },
                WordPart {
                    flags: WordPartFlags::POS,
                    start: suffix_end,
                    end: word.chars().count() - 1,
                },
            ];
            valid.push(Word {
                original: word.to_string(),
                parts,
            });
        } else if is_name(part) {
            if is_word_end(remaining) {
                valid.push(parse_allow_remaining_pos(
                    word,
                    WordPartFlags::NAME,
                    remaining.len(),
                ));
            } else if remaining.is_empty() {
                valid.push(parse_allow_remaining_pos(word, WordPartFlags::NAME, 0));
            }
        }
    }

    if valid.is_empty() {
        Err(ErrorKind::InvalidInput)
    } else {
        Ok(valid)
    }
}

#[derive(Clone, Copy)]
struct ParseOptions {
    suffix: bool,
    prefix: bool,
    root: bool,
    full_word_integrated: bool,
    correlative: bool,
    full_word_standalone: bool,
    number: bool,
    name: bool,
}

impl Default for ParseOptions {
    fn default() -> Self {
        Self {
            suffix: false,
            prefix: true,
            root: true,
            full_word_integrated: true,
            correlative: true,
            full_word_standalone: true,
            number: true,
            name: true,
        }
    }
}

fn parse_correlative_match(word: &str, correlative: Word) -> Vec<Word> {
    let correlative_len = correlative
        .parts
        .iter()
        .map(|part| part.end + 1)
        .max()
        .unwrap_or(0);

    let remaining: String = word.chars().skip(correlative_len).collect();

    if remaining.is_empty() {
        return vec![correlative];
    }

    if is_word_end(&remaining) {
        let pos = parse_allow_remaining_pos(&remaining, WordPartFlags::NONE, remaining.len());
        return vec![correlative + pos];
    }

    parse(
        &remaining,
        ParseOptions {
            suffix: true,
            prefix: false,
            root: true,
            full_word_integrated: true,
            correlative: false,
            full_word_standalone: false,
            number: false,
            name: false,
        },
    )
    .unwrap_or_default()
    .into_iter()
    .map(|part| correlative.clone() + part)
    .collect()
}

fn parse(word: &str, options: ParseOptions) -> Result<Vec<Word>, ErrorKind> {
    let mut valid: Vec<Word> = Vec::new();

    if options.full_word_standalone && is_standalone(word) {
        valid.extend(vec![Word {
            original: word.to_string(),
            parts: vec![WordPart {
                flags: WordPartFlags::FULL_WORD,
                start: 0,
                end: word.chars().count() - 1,
            }],
        }]);
    }

    if options.correlative {
        let correlative = parse_correlative(word, Some(false));

        if let Ok(result) = correlative {
            valid.extend(result)
        }
    }

    if options.number {
        let number = parse_number(word);

        if let Ok(result) = number {
            valid.extend(result)
        }
    }

    if options.name {
        let name = parse_name(word);

        if let Ok(result) = name {
            valid.extend(result);
        }
    }

    if options.correlative {
        let correlative_matches = parse_correlative(word, Some(true));

        if let Ok(correlative_matches) = correlative_matches {
            valid.extend(
                correlative_matches
                    .into_iter()
                    .flat_map(|correlative| parse_correlative_match(word, correlative)),
            );
        }
    }

    valid.extend(growing_string(word).flat_map(|part| {
        let check = is_in(
            part,
            options.suffix,
            options.prefix,
            options.root,
            options.full_word_integrated,
        );

        if check.is_empty() {
            return Vec::new();
        }

        let mut new_valid: Vec<Word> = Vec::new();

        let remaining: String = word.chars().skip(part.chars().count()).collect();

        if remaining.chars().count() > 1 {
            let first_remaining_char = &remaining[..remaining.chars().next().unwrap().len_utf8()];
            if is_interfix(first_remaining_char)
            // Check for an interfix at the first char
            {
                let remaining_parsed = parse(
                    remaining.chars().skip(1).collect::<String>().as_str(),
                    ParseOptions {
                        suffix: false,
                        prefix: false,
                        root: true,
                        full_word_integrated: true,
                        correlative: false,
                        full_word_standalone: false,
                        number: false,
                        name: false,
                    },
                );
                if let Ok(parsed) = remaining_parsed {
                    new_valid.extend(parsed.into_iter().map(|parsed_remaining| {
                        let len = part.chars().count();

                        Word {
                            original: part.to_string() + first_remaining_char,
                            parts: vec![
                                WordPart {
                                    flags: check,
                                    start: 0,
                                    end: len - 1,
                                },
                                WordPart {
                                    flags: WordPartFlags::POS,
                                    start: len,
                                    end: len,
                                },
                            ],
                        } + parsed_remaining
                    }));
                }
            }
        }

        if !check.difference(WordPartFlags::PREFIX).is_empty()
            && (is_word_end(&remaining) || (is_personal_pronoun(part) && remaining == "n"))
        {
            new_valid.push(parse_allow_remaining_pos(
                word,
                check.difference(WordPartFlags::PREFIX),
                remaining.len(),
            ));
        } else if !check.difference(WordPartFlags::PREFIX).is_empty()
            && is_country(part)
            && remaining.strip_prefix('i').is_some_and(is_word_end)
        {
            let country_len = part.chars().count();
            new_valid.push(Word {
                original: word.to_string(),
                parts: vec![
                    WordPart {
                        flags: check.difference(WordPartFlags::PREFIX),
                        start: 0,
                        end: country_len - 1,
                    },
                    WordPart {
                        flags: WordPartFlags::SUFFIX,
                        start: country_len,
                        end: country_len,
                    },
                    WordPart {
                        flags: WordPartFlags::POS,
                        start: country_len + 1,
                        end: word.chars().count() - 1,
                    },
                ],
            });
        } else {
            // try recursion
            let remaining_parsed = parse(
                &remaining,
                ParseOptions {
                    suffix: !check.difference(WordPartFlags::PREFIX).is_empty(),
                    prefix: true,
                    root: true,
                    full_word_integrated: true,
                    correlative: false,
                    full_word_standalone: check
                        .intersects(WordPartFlags::PREFIX | WordPartFlags::FULL_WORD),
                    number: false,
                    name: false,
                },
            );

            if let Ok(parsed) = remaining_parsed {
                new_valid.extend(parsed.into_iter().map(|parsed_remaining| {
                    Word {
                        original: part.to_string(),
                        parts: vec![WordPart {
                            flags: check,
                            start: 0,
                            end: part.chars().count() - 1,
                        }],
                    } + parsed_remaining
                }));
            }
        }

        new_valid
    }));

    if valid.is_empty() {
        Err(ErrorKind::InvalidInput)
    } else {
        Ok(valid)
    }
}

pub fn parse_detailed(word: &str) -> Result<Vec<Word>, ErrorKind> {
    parse(word, ParseOptions::default())
}

pub fn rank(mut options: Vec<Word>, n: Option<usize>) -> Vec<Word> {
    if options.len() <= 1 {
        return options;
    }

    options.sort_by_key(|option| {
        let Some(last_part) = option.parts.last() else {
            return (false, 0, Reverse(0), 0);
        };

        let mut lengths = option.parts.iter().map(|part| part.end - part.start + 1);
        let first_length = lengths.next().unwrap();
        let (min_length, max_length, longest_part) = lengths.enumerate().fold(
            (first_length, first_length, 0),
            |(min_length, max_length, longest_part), (index, length)| {
                (
                    min_length.min(length),
                    max_length.max(length),
                    if length > max_length {
                        index + 1
                    } else {
                        longest_part
                    },
                )
            },
        );

        (
            last_part.flags != WordPartFlags::POS,
            option.parts.len(),
            Reverse(max_length - min_length),
            longest_part,
        )
    });

    options.truncate(n.unwrap_or(options.len()));
    options
}
