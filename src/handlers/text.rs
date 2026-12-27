// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

use devkit_core::i18n::{tr, trf};
use devkit_core::storage;
use devkit_core::tools::text::{cron, diff, regex, text_tool, timestamp};
use devkit_ui::{AppWindow, CronResult, DiffLine, DiffResult, RegexMatch, RegexResult, TextApi, TextStats};
use slint::{ComponentHandle, SharedString};

use super::{error, model, row, rows_result};

/// Lines of a diff and matches of a pattern shown on screen. More would only be scrolled past.
const MAX_ITEMS: usize = 300;

pub fn bind(ui: &AppWindow) {
    let api = ui.global::<TextApi>();

    api.on_now(|| timestamp::now(timestamp::TimestampMode::EpochToHuman, timestamp::TimezoneOption::Utc).unix_seconds.into());
    api.on_timestamp(|text, local| {
        let text = text.trim();
        let is_epoch = text.trim_start_matches('-').bytes().all(|b| b.is_ascii_digit() || b == b'.');
        let input = timestamp::TimestampInput {
            input_value: text.into(),
            mode: if is_epoch { timestamp::TimestampMode::EpochToHuman } else { timestamp::TimestampMode::HumanToEpoch },
            timezone: if local { timestamp::TimezoneOption::Local } else { timestamp::TimezoneOption::Utc },
        };
        let result = timestamp::convert(&input).map_err(|e| match e {
            timestamp::TimestampError::InvalidFormat(m) | timestamp::TimestampError::OutOfBounds(m) => m,
        });
        rows_result(result.map(|t| {
            let mut list = vec![
                row("ISO 8601", &t.iso_8601),
                row("RFC 3339", t.iso_8601.replacen('T', " ", 1)),
                row("RFC 2822", t.rfc_2822),
                row("Unix seconds", t.unix_seconds),
                row("Unix milliseconds", t.unix_millis),
                row("Readable", t.human_readable),
            ];
            // The format chosen in Settings comes first.
            let preferred = (storage::load_default_timestamp_format() as usize).min(4);
            list[..=preferred].rotate_right(1);
            list
        }))
    });

    api.on_regex(|pattern, text, case_insensitive, multiline, dot_matches_newline| {
        let input = regex::RegexInput {
            pattern: pattern.into(),
            test_string: text.into(),
            flags: regex::RegexFlags { case_insensitive, multiline, dot_matches_newline },
        };
        match regex::evaluate(&input) {
            Ok(out) => RegexResult {
                count: out.total_matches as i32,
                matches: model(
                    out.matches
                        .into_iter()
                        .take(MAX_ITEMS)
                        .map(|m| RegexMatch {
                            range: trf("{} to {}", &[&m.start, &m.end]).into(),
                            groups: (m.captures.iter().enumerate())
                                .map(|(i, group)| format!("${} {group}", i + 1))
                                .collect::<Vec<_>>()
                                .join("\n")
                                .into(),
                            text: if m.text.is_empty() { tr("(empty match)").into() } else { m.text.into() },
                        })
                        .collect(),
                ),
                error: "".into(),
            },
            Err(e) => RegexResult { error: error(e), ..Default::default() },
        }
    });

    api.on_cron(|expression| {
        match cron::parse(&cron::CronInput { expression: expression.into(), next_runs_count: 6 }) {
            Ok(c) => CronResult {
                description: c.description.into(),
                runs: model(c.next_run_times.into_iter().map(SharedString::from).collect()),
                error: "".into(),
            },
            Err(e) => CronResult { error: error(e), ..Default::default() },
        }
    });

    api.on_diff(|old, new, ignore_whitespace| {
        let d = diff::compute_diff(&old, &new, ignore_whitespace);
        DiffResult {
            additions: d.additions as i32,
            deletions: d.deletions as i32,
            unchanged: d.unchanged as i32,
            hidden_lines: d.lines.len().saturating_sub(MAX_ITEMS) as i32,
            patch: d.unified_patch.into(),
            lines: model(
                d.lines
                    .into_iter()
                    .take(MAX_ITEMS)
                    .map(|l| DiffLine {
                        kind: match l.tag {
                            diff::DiffChangeTag::Delete => -1,
                            diff::DiffChangeTag::Equal => 0,
                            diff::DiffChangeTag::Insert => 1,
                        },
                        number: l.new_line_num.or(l.old_line_num).map(|n| n.to_string()).unwrap_or_default().into(),
                        text: l.text.trim_end_matches(['\n', '\r']).into(),
                    })
                    .collect(),
            ),
        }
    });

    api.on_cases(|text| model(text_tool::cases(&text).into_iter().map(|(label, value)| row(label, value)).collect()));
    api.on_stats(|text| {
        let s = text_tool::stats(&text);
        TextStats { characters: s.characters as i32, words: s.words as i32, lines: s.lines as i32, bytes: s.bytes as i32 }
    });
    api.on_line_op(|text, op| text_tool::line_op(&text, op).into());
}
