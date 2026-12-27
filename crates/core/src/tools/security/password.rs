// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

//! Secret generator: passwords, passphrases and API tokens from the OS random generator.

use std::sync::OnceLock;

/// BIP-39 English word list: 2048 distinct words, so every word adds exactly 11 bits.
static WORDS: &str = include_str!("data/bip39_english.txt");

const LOWER: &str = "abcdefghijklmnopqrstuvwxyz";
const UPPER: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const DIGITS: &str = "0123456789";
const SYMBOLS: &str = "!@#$%^&*()-_=+[]{};:,.?/";
const AMBIGUOUS: &str = "Il1O0o|";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecretKind {
    Password,
    Passphrase,
    HexToken,
    Base64Token,
}

impl SecretKind {
    pub fn from_index(i: i32) -> Self {
        match i {
            1 => Self::Passphrase,
            2 => Self::HexToken,
            3 => Self::Base64Token,
            _ => Self::Password,
        }
    }
}

#[derive(Debug, Clone)]
pub struct SecretOptions {
    pub kind: SecretKind,
    /// Characters, words or bytes depending on the kind.
    pub length: usize,
    pub upper: bool,
    pub digits: bool,
    pub symbols: bool,
    pub avoid_ambiguous: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Secret {
    pub value: String,
    pub entropy_bits: f64,
}

fn words() -> &'static [&'static str] {
    static LIST: OnceLock<Vec<&'static str>> = OnceLock::new();
    LIST.get_or_init(|| WORDS.split_whitespace().collect())
}

fn random_bytes(n: usize) -> Result<Vec<u8>, String> {
    let mut buf = vec![0u8; n];
    getrandom::fill(&mut buf).map_err(|e| format!("System random generator unavailable: {e}"))?;
    Ok(buf)
}

/// Uniform index in `0..n` (rejection sampling, so there is no modulo bias).
fn random_index(n: usize) -> Result<usize, String> {
    let n = n as u32;
    let zone = u32::MAX - u32::MAX % n;
    loop {
        let b = random_bytes(4)?;
        let v = u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
        if v < zone {
            return Ok((v % n) as usize);
        }
    }
}

pub fn generate(opts: &SecretOptions) -> Result<Secret, String> {
    match opts.kind {
        SecretKind::Password => password(opts),
        SecretKind::Passphrase => {
            let count = opts.length.clamp(3, 16);
            let list = words();
            let picked: Result<Vec<&str>, String> = (0..count).map(|_| Ok(list[random_index(list.len())?])).collect();
            Ok(Secret { value: picked?.join("-"), entropy_bits: count as f64 * (list.len() as f64).log2() })
        }
        SecretKind::HexToken => {
            let n = opts.length.clamp(8, 128);
            Ok(Secret { value: hex::encode(random_bytes(n)?), entropy_bits: n as f64 * 8.0 })
        }
        SecretKind::Base64Token => {
            use base64::Engine;
            let n = opts.length.clamp(8, 128);
            let value = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(random_bytes(n)?);
            Ok(Secret { value, entropy_bits: n as f64 * 8.0 })
        }
    }
}

fn password(opts: &SecretOptions) -> Result<Secret, String> {
    let mut classes: Vec<Vec<char>> = Vec::new();
    for (on, set) in [(true, LOWER), (opts.upper, UPPER), (opts.digits, DIGITS), (opts.symbols, SYMBOLS)] {
        if on {
            classes.push(set.chars().filter(|c| !opts.avoid_ambiguous || !AMBIGUOUS.contains(*c)).collect());
        }
    }
    let pool: Vec<char> = classes.concat();
    let length = opts.length.clamp(4, 128);
    // Redraw until every enabled class appears: unbiased among the passwords that qualify.
    loop {
        let candidate: Result<Vec<char>, String> = (0..length).map(|_| Ok(pool[random_index(pool.len())?])).collect();
        let candidate = candidate?;
        if classes.iter().all(|set| candidate.iter().any(|c| set.contains(c))) {
            return Ok(Secret {
                value: candidate.into_iter().collect(),
                entropy_bits: length as f64 * (pool.len() as f64).log2(),
            });
        }
    }
}

/// 0 = weak, 1 = fair, 2 = strong, 3 = excellent.
pub fn strength(bits: f64) -> i32 {
    match bits {
        b if b < 45.0 => 0,
        b if b < 70.0 => 1,
        b if b < 100.0 => 2,
        _ => 3,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opts(kind: SecretKind, length: usize) -> SecretOptions {
        SecretOptions { kind, length, upper: true, digits: true, symbols: true, avoid_ambiguous: true }
    }

    #[test]
    fn password_contains_every_class_and_no_ambiguous_chars() {
        for _ in 0..200 {
            let p = generate(&opts(SecretKind::Password, 4)).unwrap().value;
            assert_eq!(p.chars().count(), 4);
            for set in [LOWER, UPPER, DIGITS, SYMBOLS] {
                assert!(p.chars().any(|c| set.contains(c)), "{p}");
            }
            assert!(!p.chars().any(|c| AMBIGUOUS.contains(c)), "{p}");
        }
    }

    #[test]
    fn word_list_is_complete() {
        let unique: std::collections::HashSet<_> = words().iter().collect();
        assert_eq!(unique.len(), 2048);
        let s = generate(&opts(SecretKind::Passphrase, 5)).unwrap();
        assert_eq!(s.value.split('-').count(), 5);
        assert_eq!(s.entropy_bits, 55.0);
    }

    #[test]
    fn tokens_have_requested_size() {
        assert_eq!(generate(&opts(SecretKind::HexToken, 32)).unwrap().value.len(), 64);
        assert_eq!(generate(&opts(SecretKind::Base64Token, 32)).unwrap().value.len(), 43);
        assert_ne!(generate(&opts(SecretKind::HexToken, 32)), generate(&opts(SecretKind::HexToken, 32)));
    }
}
