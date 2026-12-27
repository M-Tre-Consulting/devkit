// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

//! Text encoder: URL, HTML, Unicode escape, hex, binary and ROT13 transformations.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Encoding {
    Url,
    Html,
    Unicode,
    Hex,
    Binary,
    Rot13,
}

impl Encoding {
    pub fn from_index(i: i32) -> Self {
        match i {
            1 => Self::Html,
            2 => Self::Unicode,
            3 => Self::Hex,
            4 => Self::Binary,
            5 => Self::Rot13,
            _ => Self::Url,
        }
    }
}

pub fn encode(text: &str, enc: Encoding) -> String {
    match enc {
        Encoding::Url => text
            .bytes()
            .map(|b| match b {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
                _ => format!("%{b:02X}"),
            })
            .collect(),
        Encoding::Html => text
            .chars()
            .map(|c| match c {
                '&' => "&amp;".into(),
                '<' => "&lt;".into(),
                '>' => "&gt;".into(),
                '"' => "&quot;".into(),
                '\'' => "&#39;".into(),
                c if c.is_ascii() => c.to_string(),
                c => format!("&#{};", c as u32),
            })
            .collect(),
        Encoding::Unicode => {
            let mut out = String::new();
            for c in text.chars() {
                if c.is_ascii() && !c.is_ascii_control() && c != '\\' {
                    out.push(c);
                } else {
                    let mut buf = [0u16; 2];
                    for u in c.encode_utf16(&mut buf) {
                        out.push_str(&format!("\\u{u:04x}"));
                    }
                }
            }
            out
        }
        Encoding::Hex => text.bytes().map(|b| format!("{b:02x}")).collect::<Vec<_>>().join(" "),
        Encoding::Binary => text.bytes().map(|b| format!("{b:08b}")).collect::<Vec<_>>().join(" "),
        Encoding::Rot13 => rot13(text),
    }
}

pub fn decode(text: &str, enc: Encoding) -> Result<String, String> {
    match enc {
        Encoding::Url => percent_decode(&text.replace('+', " ")),
        Encoding::Html => Ok(html_decode(text)),
        Encoding::Unicode => unicode_decode(text),
        Encoding::Hex => {
            let lower = text.to_ascii_lowercase().replace("0x", "").replace("\\x", "");
            let digits: String = lower.chars().filter(|c| !c.is_whitespace() && !matches!(c, ',' | ':' | '-')).collect();
            let bytes = hex::decode(&digits).map_err(|e| format!("Not valid hex: {e}"))?;
            utf8(bytes)
        }
        Encoding::Binary => {
            let digits: String = text.chars().filter(|c| !c.is_whitespace()).collect();
            if !digits.bytes().all(|b| b == b'0' || b == b'1') {
                return Err("Binary input may only contain 0 and 1".into());
            }
            if digits.len() % 8 != 0 {
                return Err("Binary input must be a multiple of 8 bits".into());
            }
            utf8((0..digits.len()).step_by(8).filter_map(|i| u8::from_str_radix(&digits[i..i + 8], 2).ok()).collect())
        }
        Encoding::Rot13 => Ok(rot13(text)),
    }
}

fn utf8(bytes: Vec<u8>) -> Result<String, String> {
    String::from_utf8(bytes).map_err(|_| "The decoded bytes are not UTF-8 text".into())
}

fn rot13(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            'a'..='z' => ((c as u8 - b'a' + 13) % 26 + b'a') as char,
            'A'..='Z' => ((c as u8 - b'A' + 13) % 26 + b'A') as char,
            _ => c,
        })
        .collect()
}

pub fn percent_decode(text: &str) -> Result<String, String> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let pair = bytes.get(i + 1..i + 3).ok_or("Incomplete % escape at the end")?;
            let hi = (pair[0] as char).to_digit(16);
            let lo = (pair[1] as char).to_digit(16);
            match (hi, lo) {
                (Some(h), Some(l)) => out.push((h * 16 + l) as u8),
                _ => return Err(format!("Invalid % escape at position {}", i + 1)),
            }
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    utf8(out)
}

fn html_decode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(pos) = rest.find('&') {
        out.push_str(&rest[..pos]);
        rest = &rest[pos..];
        let decoded = rest.find(';').filter(|&end| end <= 12).and_then(|end| {
            let name = &rest[1..end];
            let c = match name {
                "amp" => '&',
                "lt" => '<',
                "gt" => '>',
                "quot" => '"',
                "apos" => '\'',
                "nbsp" => '\u{a0}',
                "copy" => '©',
                "reg" => '®',
                "trade" => '™',
                "euro" => '€',
                "hellip" => '…',
                "ndash" => '\u{2013}',
                "mdash" => '\u{2014}',
                _ => {
                    let num = name.strip_prefix('#')?;
                    let code = match num.strip_prefix(['x', 'X']) {
                        Some(h) => u32::from_str_radix(h, 16).ok()?,
                        None => num.parse().ok()?,
                    };
                    char::from_u32(code)?
                }
            };
            Some((c, end))
        });
        match decoded {
            Some((c, end)) => {
                out.push(c);
                rest = &rest[end + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

fn unicode_decode(text: &str) -> Result<String, String> {
    let mut units: Vec<u16> = Vec::new();
    let mut buf = [0u16; 2];
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\\' {
            units.extend_from_slice(c.encode_utf16(&mut buf));
            continue;
        }
        match chars.next() {
            Some('u') if chars.peek() == Some(&'{') => {
                chars.next();
                let hex: String = chars.by_ref().take_while(|c| *c != '}').collect();
                let c = u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32);
                let c = c.ok_or_else(|| format!("Invalid escape \\u{{{hex}}}"))?;
                units.extend_from_slice(c.encode_utf16(&mut buf));
            }
            Some('u') => {
                let hex: String = chars.by_ref().take(4).collect();
                match u16::from_str_radix(&hex, 16) {
                    Ok(u) if hex.len() == 4 => units.push(u),
                    _ => return Err(format!("Invalid escape \\u{hex}")),
                }
            }
            Some('n') => units.push(10),
            Some('r') => units.push(13),
            Some('t') => units.push(9),
            Some(o) => units.extend_from_slice(o.encode_utf16(&mut buf)),
            None => units.push('\\' as u16),
        }
    }
    String::from_utf16(&units).map_err(|_| "Unpaired surrogate in the escapes".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_encoding_round_trips() {
        let samples = ["Hello, World!", "a=1&b=<\"x'>", "caffè 🚀\n\ttab \\ slash", ""];
        for i in 0..6 {
            let e = Encoding::from_index(i);
            for s in samples {
                assert_eq!(decode(&encode(s, e), e).as_deref(), Ok(s), "{e:?}");
            }
        }
    }

    #[test]
    fn known_values() {
        assert_eq!(encode("a b/ü", Encoding::Url), "a%20b%2F%C3%BC");
        assert_eq!(encode("🚀", Encoding::Unicode), "\\ud83d\\ude80");
        assert_eq!(decode("&lt;b&gt; &#x41; &unknown; &", Encoding::Html).unwrap(), "<b> A &unknown; &");
        assert_eq!(decode("0x48, 0x69", Encoding::Hex).unwrap(), "Hi");
        assert_eq!(decode("\\u{1F680}", Encoding::Unicode).unwrap(), "🚀");
    }

    #[test]
    fn bad_input_is_an_error_not_a_panic() {
        for (s, e) in [("%", 0), ("%zé", 0), ("\\ud83d", 2), ("\\uéé", 2), ("abc", 3), ("0101", 4), ("2", 4)] {
            assert!(decode(s, Encoding::from_index(e)).is_err(), "{s}");
        }
        assert_eq!(decode("&é&#xzz;", Encoding::Html).unwrap(), "&é&#xzz;");
    }
}
