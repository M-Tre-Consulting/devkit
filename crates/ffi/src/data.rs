// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

use devkit_core::tools::data::{base64, encoder, formatter, gzip, json_yaml, number_base, url_tool};

use crate::{fail, filled, row, Result, Row};

#[uniffi::export]
pub fn base64_convert(text: String, encode: bool, url_safe: bool, padding: bool) -> Result<String> {
    let input = base64::Base64Input {
        input_text: text,
        mode: if encode { base64::Base64Mode::Encode } else { base64::Base64Mode::Decode },
        variant: if url_safe { base64::Base64Variant::UrlSafe } else { base64::Base64Variant::Standard },
        padding,
    };
    base64::convert(&input).map(|o| o.output_text).map_err(fail)
}

#[uniffi::export]
pub fn json_yaml_convert(text: String, to_yaml: bool, indent: u8) -> Result<String> {
    use json_yaml::ConversionDirection::{JsonToYaml, YamlToJson};
    let direction = if to_yaml { JsonToYaml } else { YamlToJson };
    json_yaml::convert(&json_yaml::JsonYamlInput { source_text: text, direction, indent_size: indent })
        .map(|o| o.converted_text)
        .map_err(fail)
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct GzipResult {
    pub text: String,
    pub size_before: u64,
    pub size_after: u64,
}

/// Compressed data is Base64 text.
#[uniffi::export]
pub fn gzip_convert(text: String, compress: bool) -> Result<GzipResult> {
    let mode = if compress { gzip::GzipMode::Compress } else { gzip::GzipMode::Decompress };
    gzip::process(&gzip::GzipInput { input_data: text, mode })
        .map(|o| GzipResult {
            text: o.result_data,
            size_before: o.original_size as u64,
            size_after: o.processed_size as u64,
        })
        .map_err(fail)
}

/// `language`: JSON, YAML, XML, SQL, TOML.
#[uniffi::export]
pub fn format_code(text: String, language: i32, indent: u8) -> Result<String> {
    let language = formatter::SupportedLanguage::from_index(language);
    formatter::format(&formatter::FormatterInput { source_code: text, language, indent_size: indent })
        .map(|o| o.formatted_code)
        .map_err(fail)
}

/// `encoding`: URL, HTML, Unicode, hex, binary, ROT13.
#[uniffi::export]
pub fn encode_text(text: String, encoding: i32, encode: bool) -> Result<String> {
    let encoding = encoder::Encoding::from_index(encoding);
    if encode {
        Ok(encoder::encode(&text, encoding))
    } else {
        encoder::decode(&text, encoding).map_err(fail)
    }
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct NumberResult {
    pub rows: Vec<Row>,
    /// Most significant first.
    pub bits: Vec<bool>,
}

/// `base` 0 follows the prefix of the number.
#[uniffi::export]
pub fn convert_number(text: String, base: u32, width: u32) -> Result<NumberResult> {
    let n = number_base::convert(&text, base, width).map_err(fail)?;
    Ok(NumberResult {
        rows: vec![
            row("Decimal", n.decimal),
            row("Signed decimal", n.signed),
            row("Hexadecimal", n.hex),
            row("Binary", n.binary),
            row("Octal", n.octal),
        ],
        bits: n.bits,
    })
}

/// The number with one bit flipped, written in the same base.
#[uniffi::export]
pub fn flip_bit(text: String, base: u32, width: u32, bit: u32) -> String {
    number_base::toggle_bit(&text, base, width, bit).unwrap_or(text)
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct UrlResult {
    /// The link without tracking parameters, if it had any.
    pub cleaned: Option<String>,
    pub parts: Vec<Row>,
    pub params: Vec<Row>,
}

#[uniffi::export]
pub fn inspect_url(text: String) -> Result<UrlResult> {
    let u = url_tool::inspect(&text).map_err(fail)?;
    Ok(UrlResult {
        cleaned: (u.cleaned != u.normalized).then_some(u.cleaned),
        parts: filled(vec![
            row("Host", u.host),
            row("Scheme", u.scheme),
            row("Port", u.port),
            row("User", u.username),
            row("Path", u.path),
            row("Fragment", u.fragment),
        ]),
        params: u.params.into_iter().map(|(k, v)| row(&k, v)).collect(),
    })
}
