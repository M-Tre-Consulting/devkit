// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

//! Single source of truth for the tool list shown on Home, Recent and Favorites.
//!
//! The IDs are persisted (recents / favorites), so never renumber existing entries.

use crate::i18n::tr;

/// Tool categories. The order is the order of the sections on Home.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    Network,
    Security,
    Data,
    Text,
    Design,
}

impl Category {
    pub const ALL: [Category; 5] =
        [Category::Network, Category::Security, Category::Data, Category::Text, Category::Design];

    /// Index shared with the UI (`Tone` in crates/ui/ui/theme/tone.slint).
    pub fn id(self) -> i32 {
        self as i32
    }

    pub fn from_id(id: i32) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.id() == id)
    }
}

/// Static description of one tool.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ToolDef {
    pub id: i32,
    pub title: &'static str,
    pub description: &'static str,
    pub category: Category,
    /// Extra search terms (lowercase).
    pub keywords: &'static str,
}

const fn tool(
    id: i32,
    title: &'static str,
    description: &'static str,
    category: Category,
    keywords: &'static str,
) -> ToolDef {
    ToolDef { id, title, description, category, keywords }
}

#[rustfmt::skip]
pub const TOOLS: &[ToolDef] = &[
    tool(1, "Subnet Calculator", "CIDR, masks and host ranges", Category::Network, "ip ipv4 cidr network mask netmask broadcast lan wildcard"),
    tool(2, "Hash Calculator", "MD5, SHA and BLAKE digests", Category::Security, "md5 sha sha1 sha256 sha512 blake checksum digest verify"),
    tool(3, "Base64", "Encode and decode text", Category::Data, "base64 encode decode url-safe"),
    tool(4, "UUID Generator", "v1, v4 and v7 in bulk", Category::Security, "uuid guid v4 v7 v1 id random"),
    tool(5, "Timestamp", "Epoch and date conversion", Category::Text, "time date epoch unix iso 8601 rfc 2822 timezone"),
    tool(6, "Regex Tester", "Live matches and groups", Category::Text, "regex regexp pattern match capture"),
    tool(7, "JSON / YAML", "Convert in both directions", Category::Data, "json yaml yml convert config"),
    tool(8, "Cron Parser", "Schedules in plain English", Category::Text, "cron crontab schedule job"),
    tool(9, "GZip", "Compress and decompress", Category::Data, "gzip zip compress deflate decompress"),
    tool(10, "Code Formatter", "JSON, YAML, XML, SQL, TOML", Category::Data, "format pretty beautify json xml sql yaml toml"),
    tool(11, "Chmod Calculator", "Octal and symbolic modes", Category::Security, "chmod permission unix octal rwx"),
    tool(12, "Color Converter", "HEX, RGB, HSL, HSV, CMYK", Category::Design, "color colour hex rgb hsl hsv cmyk"),
    tool(13, "Contrast Checker", "WCAG ratio with preview", Category::Design, "contrast wcag accessibility a11y aa aaa"),
    tool(14, "JWT Decoder", "Claims, algorithm and expiry", Category::Security, "jwt token bearer oauth claims"),
    tool(15, "Diff Studio", "Compare text line by line", Category::Text, "diff compare patch text"),
    tool(16, "QR Studio", "Links, Wi-Fi and live 2FA", Category::Design, "qr code wifi totp 2fa otp"),
    tool(17, "HTTP Client", "Send requests, import cURL", Category::Network, "http https curl rest api request get post"),
    tool(18, "LAN Scout", "Find hosts and open ports", Category::Network, "lan port scan network host discovery service"),
    tool(19, "TLS Inspector", "Certificates and ciphers", Category::Network, "tls ssl https certificate cert x509 expiry cipher san"),
    tool(20, "Number Base", "Binary, octal, decimal, hex", Category::Data, "number base binary octal decimal hexadecimal hex bits convert radix two's complement"),
    tool(21, "Password Generator", "Passwords, phrases, tokens", Category::Security, "password passphrase secret token api key random generator entropy"),
    tool(22, "URL Inspector", "Parts, parameters, trackers", Category::Data, "url uri query parameters parse link utm tracking clean"),
    tool(23, "Text Toolkit", "Cases, lines and counts", Category::Text, "text case camel snake kebab pascal sort dedupe lines words count"),
    tool(24, "DNS Lookup", "A, MX, TXT and more", Category::Network, "dns domain lookup dig nslookup mx txt cname ns aaaa ptr reverse"),
    tool(25, "Text Encoder", "URL, HTML, Unicode, hex", Category::Data, "encode decode escape url percent html entities unicode hex binary rot13"),
    tool(26, "Cheat Sheet", "HTTP codes, ports, signals", Category::Network, "reference http status code port signal exit code cheat sheet"),
];

/// Highest valid tool ID.
pub const MAX_TOOL_ID: i32 = TOOLS.len() as i32;

pub fn in_category(category: Category) -> impl Iterator<Item = &'static ToolDef> {
    TOOLS.iter().filter(move |t| t.category == category)
}

pub fn find(id: i32) -> Option<&'static ToolDef> {
    TOOLS.iter().find(|t| t.id == id)
}

/// Case-insensitive search across title, description and keywords.
/// Every whitespace-separated term must match somewhere.
pub fn search(query: &str) -> Vec<&'static ToolDef> {
    let terms: Vec<String> = query.split_whitespace().map(|t| t.to_lowercase()).collect();
    if terms.is_empty() {
        return TOOLS.iter().collect();
    }
    let mut scored: Vec<(i32, &'static ToolDef)> = TOOLS
        .iter()
        .filter_map(|t| {
            let title = tr(t.title).to_lowercase();
            let hay = format!("{title} {} {} {} {}", tr(t.description), t.title, t.description, t.keywords).to_lowercase();
            if !terms.iter().all(|term| hay.contains(term.as_str())) {
                return None;
            }
            // Title prefix matches rank first, then title matches, then the rest.
            let score = if title.starts_with(terms[0].as_str()) {
                0
            } else if title.contains(terms[0].as_str()) {
                1
            } else {
                2
            };
            Some((score, t))
        })
        .collect();
    scored.sort_by_key(|(score, t)| (*score, t.id));
    scored.into_iter().map(|(_, t)| t).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_unique_and_contiguous() {
        for (i, t) in TOOLS.iter().enumerate() {
            assert_eq!(t.id, i as i32 + 1);
        }
        assert_eq!(TOOLS.len() as i32, MAX_TOOL_ID);
    }

    #[test]
    fn every_category_has_tools() {
        assert_eq!(Category::ALL.iter().map(|c| in_category(*c).count()).sum::<usize>(), TOOLS.len());
        for c in Category::ALL {
            assert!(in_category(c).count() > 0);
            assert_eq!(Category::from_id(c.id()), Some(c));
        }
    }

    #[test]
    fn search_matches_keywords_and_ranks_titles() {
        let r = search("sha256");
        assert_eq!(r[0].id, 2);
        let r = search("cert");
        assert_eq!(r[0].id, 19);
        let r = search("j");
        assert_eq!(r[0].id, 7); // "JSON / YAML" title prefix before "JWT" (id order)
        assert!(search("zzzz-nothing").is_empty());
        assert_eq!(search("  ").len(), TOOLS.len());
    }
}
