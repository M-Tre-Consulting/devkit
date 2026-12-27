// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

//! Text toolkit: identifier case conversion, line operations and statistics.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextStats {
    pub characters: usize,
    pub words: usize,
    pub lines: usize,
    pub bytes: usize,
}

pub fn stats(text: &str) -> TextStats {
    TextStats {
        characters: text.chars().count(),
        words: text.split_whitespace().count(),
        lines: text.lines().count(),
        bytes: text.len(),
    }
}

/// Split into words on separators and camelCase humps ("parseHTTPResponse2" -> parse HTTP Response2).
fn split_words(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut words = Vec::new();
    let mut cur = String::new();
    for (i, &c) in chars.iter().enumerate() {
        if !c.is_alphanumeric() {
            // Apostrophes belong to the word ("don't" -> "dont"), everything else separates.
            if !matches!(c, '\'' | '’') && !cur.is_empty() {
                words.push(std::mem::take(&mut cur));
            }
            continue;
        }
        if c.is_uppercase() && !cur.is_empty() {
            let prev_lower = i > 0 && !chars[i - 1].is_uppercase();
            let next_lower = chars.get(i + 1).is_some_and(|n| n.is_lowercase());
            if prev_lower || next_lower {
                words.push(std::mem::take(&mut cur));
            }
        }
        cur.push(c);
    }
    if !cur.is_empty() {
        words.push(cur);
    }
    words
}

fn capitalize(word: &str) -> String {
    let mut chars = word.chars();
    match chars.next() {
        Some(c) => c.to_uppercase().collect::<String>() + &chars.as_str().to_lowercase(),
        None => String::new(),
    }
}

fn per_line(text: &str, f: impl Fn(&str) -> String) -> String {
    text.lines().map(f).collect::<Vec<_>>().join("\n")
}

/// Every supported case as (label, converted text). Multi-line input is converted line by line.
pub fn cases(text: &str) -> Vec<(&'static str, String)> {
    let lower = |l: &str| split_words(l).iter().map(|w| w.to_lowercase()).collect::<Vec<_>>();
    let caps = |l: &str| split_words(l).iter().map(|w| capitalize(w)).collect::<Vec<_>>();
    vec![
        ("camelCase", per_line(text, |l| {
            let w = caps(l);
            w.first().map(|f| f.to_lowercase() + &w[1..].concat()).unwrap_or_default()
        })),
        ("PascalCase", per_line(text, |l| caps(l).concat())),
        ("snake_case", per_line(text, |l| lower(l).join("_"))),
        ("kebab-case", per_line(text, |l| lower(l).join("-"))),
        ("CONSTANT_CASE", per_line(text, |l| lower(l).join("_").to_uppercase())),
        ("dot.case", per_line(text, |l| lower(l).join("."))),
        ("Title Case", per_line(text, |l| caps(l).join(" "))),
        ("lowercase", text.to_lowercase()),
        ("UPPERCASE", text.to_uppercase()),
    ]
}

/// Line operations, indexed as shown in the UI.
pub fn line_op(text: &str, op: i32) -> String {
    let mut lines: Vec<&str> = text.lines().collect();
    match op {
        0 => lines.sort_by_key(|l| l.to_lowercase()),
        1 => {
            lines.sort_by_key(|l| l.to_lowercase());
            lines.reverse();
        }
        2 => {
            let mut seen = std::collections::HashSet::new();
            lines.retain(|l| seen.insert(*l));
        }
        3 => lines.reverse(),
        4 => lines.iter_mut().for_each(|l| *l = l.trim()),
        5 => lines.retain(|l| !l.trim().is_empty()),
        6 => return lines.join(" "),
        _ => {}
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn case(text: &str, name: &str) -> String {
        cases(text).into_iter().find(|(n, _)| *n == name).unwrap().1
    }

    #[test]
    fn splits_identifiers() {
        assert_eq!(case("parseHTTPResponse", "snake_case"), "parse_http_response");
        assert_eq!(case("user-profile page", "camelCase"), "userProfilePage");
        assert_eq!(case("MAX_RETRY_COUNT", "PascalCase"), "MaxRetryCount");
        assert_eq!(case("don't stop", "kebab-case"), "dont-stop");
        assert_eq!(case("fooBar\nbaz qux", "CONSTANT_CASE"), "FOO_BAR\nBAZ_QUX");
        assert_eq!(case("", "camelCase"), "");
    }

    #[test]
    fn line_operations() {
        assert_eq!(line_op("b\nA\nc", 0), "A\nb\nc");
        assert_eq!(line_op("b\nA\nc", 1), "c\nb\nA");
        assert_eq!(line_op("a\nb\na", 2), "a\nb");
        assert_eq!(line_op("a\nb", 3), "b\na");
        assert_eq!(line_op(" a \nb ", 4), "a\nb");
        assert_eq!(line_op("a\n \nb", 5), "a\nb");
        assert_eq!(line_op("a\nb", 6), "a b");
    }

    #[test]
    fn counts() {
        let s = stats("ciao però\nok");
        assert_eq!((s.characters, s.words, s.lines, s.bytes), (12, 3, 2, 13));
    }
}
