// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

//! Translations of text that comes from Rust: tool names, result labels, messages.
//!
//! English text is the key, as in gettext. The Slint markup uses `@tr("...")` with the same
//! `lang/<code>/LC_MESSAGES/devkit-ui.po` files. To add a language, add its file there and a line
//! to [`LANGUAGES`].

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::OnceLock;

/// Language code and translation file. English needs none.
pub const LANGUAGES: [(&str, &str); 1] =
    [("it", include_str!("../../../lang/it/LC_MESSAGES/devkit-ui.po"))];

/// 0 = English, otherwise index into `LANGUAGES` plus one.
static CURRENT: AtomicUsize = AtomicUsize::new(0);
static CATALOGS: [OnceLock<Catalog>; LANGUAGES.len()] = [const { OnceLock::new() }; LANGUAGES.len()];

struct Catalog {
    exact: HashMap<String, String>,
    /// Entries with `{}`: literal parts and translation, most specific first.
    patterns: Vec<(Vec<String>, String)>,
}

/// Select a language by code such as "it". Unknown codes select English. Returns the code in use.
pub fn select(code: &str) -> &'static str {
    let index = LANGUAGES.iter().position(|(c, _)| *c == code).map_or(0, |i| i + 1);
    CURRENT.store(index, Ordering::Relaxed);
    index.checked_sub(1).map_or("en", |i| LANGUAGES[i].0)
}

fn catalog() -> Option<&'static Catalog> {
    let i = CURRENT.load(Ordering::Relaxed).checked_sub(1)?;
    Some(CATALOGS[i].get_or_init(|| Catalog::new(LANGUAGES[i].1)))
}

/// Translate a fixed text. Returns it unchanged if there is no translation.
pub fn tr(text: &str) -> &str {
    catalog().and_then(|c| c.exact.get(text)).map_or(text, |t| t.as_str())
}

/// Translate `text` and replace each `{}` with the next argument.
pub fn trf(text: &str, args: &[&dyn std::fmt::Display]) -> String {
    let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
    fill(tr(text), args.iter().map(String::as_str))
}

/// Translate a finished message, such as an error from an engine: "Invalid port '99999'" is
/// recognised as "Invalid port '{}'".
pub fn tr_message(message: &str) -> String {
    let Some(c) = catalog() else { return message.into() };
    if let Some(t) = c.exact.get(message) {
        return t.clone();
    }
    c.patterns
        .iter()
        .find_map(|(parts, t)| captures(parts, message).map(|args| fill(t, args.into_iter().map(tr))))
        .unwrap_or_else(|| message.into())
}

fn fill<'a>(template: &str, mut args: impl Iterator<Item = &'a str>) -> String {
    let mut out = String::new();
    for (i, part) in template.split("{}").enumerate() {
        if i > 0 {
            out.push_str(args.next().unwrap_or_default());
        }
        out.push_str(part);
    }
    out
}

/// What the gaps between `parts` hold in `text`, if it has that form.
fn captures<'a>(parts: &[String], text: &'a str) -> Option<Vec<&'a str>> {
    let mut rest = text.strip_prefix(parts[0].as_str())?;
    let mut out = Vec::new();
    for (i, part) in parts.iter().enumerate().skip(1) {
        let last = i == parts.len() - 1;
        let at = if last { rest.strip_suffix(part.as_str())?.len() } else { rest.find(part.as_str())? };
        out.push(&rest[..at]);
        rest = &rest[at + part.len()..];
    }
    Some(out)
}

impl Catalog {
    /// Reads the subset of the .po format the files use: single-line `msgid` and `msgstr` pairs.
    fn new(po: &str) -> Self {
        let unquote = |s: &str| s.trim().trim_start_matches('"').strip_suffix('"').unwrap_or("").replace("\\\"", "\"").replace("\\\\", "\\");
        let mut exact = HashMap::new();
        let mut id = String::new();
        for line in po.lines() {
            if let Some(s) = line.strip_prefix("msgid ") {
                id = unquote(s);
            } else if let Some(s) = line.strip_prefix("msgstr ") {
                let text = unquote(s);
                if !id.is_empty() && !text.is_empty() {
                    exact.insert(std::mem::take(&mut id), text);
                }
            }
        }
        // Short literals such as "in {}" would match unrelated text.
        let mut patterns: Vec<(Vec<String>, String)> = exact
            .iter()
            .filter(|(id, _)| id.contains("{}") && id.replace("{}", "").chars().filter(|c| c.is_alphabetic()).count() >= 8)
            .map(|(id, t)| (id.split("{}").map(String::from).collect(), t.clone()))
            .collect();
        patterns.sort_by_key(|(parts, _)| (std::cmp::Reverse(parts.concat().len()), parts.concat()));
        Self { exact, patterns }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_are_consistent() {
        for (code, po) in LANGUAGES {
            let c = Catalog::new(po);
            assert!(c.exact.len() > 600, "{code}");
            for (id, t) in &c.exact {
                assert_eq!(id.matches("{}").count(), t.matches("{}").count(), "{code}: {id}");
            }
            // Names and formats that are written the same way in every language.
            let same = [
                "LAN Scout", "Base64", "JSON / YAML", "GZip", "Diff Studio", "QR Studio",
                "JSON, YAML, XML, SQL, TOML", "HEX, RGB, HSL, HSV, CMYK", "URL, HTML, Unicode, hex",
            ];
            let missing: Vec<&str> = crate::catalog::TOOLS
                .iter()
                .flat_map(|t| [t.title, t.description])
                .filter(|text| !same.contains(text) && !c.exact.contains_key(*text))
                .collect();
            assert!(missing.is_empty(), "{code}: {missing:?}");
        }
    }

    // CURRENT is shared by all tests, so these work on a catalogue directly.
    #[test]
    fn recognises_finished_messages() {
        let c = Catalog::new(LANGUAGES[0].1);
        let translate = |m: &str| {
            c.patterns.iter().find_map(|(p, t)| captures(p, m).map(|a| fill(t, a.into_iter())))
        };
        assert_eq!(translate("Invalid port '99999'").unwrap(), "Porta non valida '99999'");
        assert_eq!(translate("Could not connect to a.b:443 (timed out)").unwrap(), "Connessione a a.b:443 non riuscita (timed out)");
        assert_eq!(translate("something in English"), None);
        // Overlapping prefix and suffix must not panic.
        assert_eq!(captures(&["aa".into(), "a".into()], "aa"), None);
    }

    #[test]
    fn english_is_unchanged() {
        assert_eq!(tr("Copied"), "Copied");
        assert_eq!(trf("{} of {}", &[&1, &"b"]), "1 of b");
        assert_eq!(tr_message("Invalid port 'x'"), "Invalid port 'x'");
    }
}
