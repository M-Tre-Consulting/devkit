// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

use devkit_core::storage;
use devkit_core::tools::text::{cron, diff, regex, text_tool, timestamp};

use crate::{fail, row, Result, Row};

/// Lines of a diff and matches of a pattern handed to the screen. More would only be scrolled past.
const MAX_ITEMS: usize = 300;

/// Every format of an epoch or a date, starting with the one chosen in Settings.
#[uniffi::export]
pub fn convert_timestamp(text: String, local: bool) -> Result<Vec<Row>> {
    let text = text.trim();
    let is_epoch = text.trim_start_matches('-').bytes().all(|b| b.is_ascii_digit() || b == b'.');
    let t = timestamp::convert(&timestamp::TimestampInput {
        input_value: text.into(),
        mode: if is_epoch { timestamp::TimestampMode::EpochToHuman } else { timestamp::TimestampMode::HumanToEpoch },
        timezone: if local { timestamp::TimezoneOption::Local } else { timestamp::TimezoneOption::Utc },
    })
    .map_err(|e| match e {
        timestamp::TimestampError::InvalidFormat(m) | timestamp::TimestampError::OutOfBounds(m) => fail(m),
    })?;
    let mut rows = vec![
        row("ISO 8601", t.iso_8601.clone()),
        row("RFC 3339", t.iso_8601.replacen('T', " ", 1)),
        row("RFC 2822", t.rfc_2822),
        row("Unix seconds", t.unix_seconds),
        row("Unix milliseconds", t.unix_millis),
        row("Readable", t.human_readable),
    ];
    let preferred = (storage::load_default_timestamp_format().max(0) as usize).min(4);
    rows[..=preferred].rotate_right(1);
    Ok(rows)
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct RegexMatch {
    pub text: String,
    pub start: u64,
    pub end: u64,
    pub groups: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct RegexResult {
    pub total: u64,
    pub matches: Vec<RegexMatch>,
}

/// `start` and `end` are byte offsets in UTF-8.
#[uniffi::export]
pub fn test_regex(
    pattern: String,
    text: String,
    ignore_case: bool,
    multi_line: bool,
    dot_matches_newline: bool,
) -> Result<RegexResult> {
    let out = regex::evaluate(&regex::RegexInput {
        pattern,
        test_string: text,
        flags: regex::RegexFlags { case_insensitive: ignore_case, multiline: multi_line, dot_matches_newline },
    })
    .map_err(fail)?;
    Ok(RegexResult {
        total: out.total_matches as u64,
        matches: out
            .matches
            .into_iter()
            .take(MAX_ITEMS)
            .map(|m| RegexMatch { text: m.text, start: m.start as u64, end: m.end as u64, groups: m.captures })
            .collect(),
    })
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct CronResult {
    pub description: String,
    pub next_runs: Vec<String>,
}

#[uniffi::export]
pub fn explain_cron(expression: String) -> Result<CronResult> {
    let c = cron::parse(&cron::CronInput { expression, next_runs_count: 6 }).map_err(fail)?;
    Ok(CronResult { description: c.description, next_runs: c.next_run_times })
}

#[derive(Debug, Clone, Copy, PartialEq, uniffi::Enum)]
pub enum DiffKind {
    Same,
    Added,
    Removed,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct DiffLine {
    pub kind: DiffKind,
    pub number: u32,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct DiffResult {
    pub lines: Vec<DiffLine>,
    pub added: u32,
    pub removed: u32,
    pub unchanged: u32,
    /// Lines left out of `lines`. The patch has them all.
    pub hidden: u32,
    pub patch: String,
}

#[uniffi::export]
pub fn compare_texts(before: String, after: String, ignore_whitespace: bool) -> DiffResult {
    let d = diff::compute_diff(&before, &after, ignore_whitespace);
    DiffResult {
        added: d.additions as u32,
        removed: d.deletions as u32,
        unchanged: d.unchanged as u32,
        hidden: d.lines.len().saturating_sub(MAX_ITEMS) as u32,
        patch: d.unified_patch,
        lines: d
            .lines
            .into_iter()
            .take(MAX_ITEMS)
            .map(|l| DiffLine {
                kind: match l.tag {
                    diff::DiffChangeTag::Equal => DiffKind::Same,
                    diff::DiffChangeTag::Insert => DiffKind::Added,
                    diff::DiffChangeTag::Delete => DiffKind::Removed,
                },
                number: l.new_line_num.or(l.old_line_num).unwrap_or(0) as u32,
                text: l.text.trim_end_matches(['\n', '\r']).into(),
            })
            .collect(),
    }
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct TextStats {
    pub characters: u64,
    pub words: u64,
    pub lines: u64,
    pub bytes: u64,
}

#[uniffi::export]
pub fn count_text(text: String) -> TextStats {
    let s = text_tool::stats(&text);
    TextStats {
        characters: s.characters as u64,
        words: s.words as u64,
        lines: s.lines as u64,
        bytes: s.bytes as u64,
    }
}

#[uniffi::export]
pub fn text_cases(text: String) -> Vec<Row> {
    text_tool::cases(&text).into_iter().map(|(label, value)| row(label, value)).collect()
}

/// `operation`: sort, sort backwards, remove duplicates, reverse, trim, remove empty lines, join.
#[uniffi::export]
pub fn edit_lines(text: String, operation: i32) -> String {
    text_tool::line_op(&text, operation)
}
