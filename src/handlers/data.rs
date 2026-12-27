// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

use devkit_core::tools::data::{base64, encoder, formatter, gzip, json_yaml, number_base, url_tool};
use devkit_ui::{AppWindow, DataApi, GzipResult, NumberResult, Row, UrlResult};
use slint::ComponentHandle;

use super::{error, model, row, rows, text_result};

pub fn bind(ui: &AppWindow) {
    let api = ui.global::<DataApi>();

    api.on_base64(|text, encode, url_safe, padding| {
        let input = base64::Base64Input {
            input_text: text.into(),
            mode: if encode { base64::Base64Mode::Encode } else { base64::Base64Mode::Decode },
            variant: if url_safe { base64::Base64Variant::UrlSafe } else { base64::Base64Variant::Standard },
            padding,
        };
        text_result(base64::convert(&input).map(|o| o.output_text))
    });

    api.on_json_yaml(|text, to_yaml, indent| {
        use json_yaml::ConversionDirection::{JsonToYaml, YamlToJson};
        let input = json_yaml::JsonYamlInput {
            source_text: text.into(),
            direction: if to_yaml { JsonToYaml } else { YamlToJson },
            indent_size: indent as u8,
        };
        text_result(json_yaml::convert(&input).map(|o| o.converted_text))
    });

    api.on_gzip(|text, compress| {
        let mode = if compress { gzip::GzipMode::Compress } else { gzip::GzipMode::Decompress };
        match gzip::process(&gzip::GzipInput { input_data: text.into(), mode }) {
            Ok(o) => GzipResult {
                text: o.result_data.into(),
                original: format!("{} B", o.original_size).into(),
                processed: format!("{} B", o.processed_size).into(),
                change: match o.original_size {
                    0 => "0%".into(),
                    size => format!("{:+.0}%", (o.processed_size as f64 / size as f64 - 1.0) * 100.0).into(),
                },
                error: "".into(),
            },
            Err(e) => GzipResult { error: error(e), ..Default::default() },
        }
    });

    api.on_format(|text, language, indent| {
        let input = formatter::FormatterInput {
            source_code: text.into(),
            language: formatter::SupportedLanguage::from_index(language),
            indent_size: indent as u8,
        };
        text_result(formatter::format(&input).map(|o| o.formatted_code))
    });

    api.on_encode(|text, encoding, encode| {
        let encoding = encoder::Encoding::from_index(encoding);
        text_result(if encode { Ok(encoder::encode(&text, encoding)) } else { encoder::decode(&text, encoding) })
    });

    api.on_number(|text, base, width| match number_base::convert(&text, base as u32, width as u32) {
        Ok(n) => NumberResult {
            rows: rows(vec![
                row("Decimal", n.decimal),
                row("Signed decimal", n.signed),
                row("Hexadecimal", n.hex),
                row("Binary", n.binary),
                row("Octal", n.octal),
            ]),
            bits: model(n.bits),
            error: "".into(),
        },
        Err(e) => NumberResult { error: error(e), ..Default::default() },
    });
    api.on_number_toggle_bit(|text, base, width, bit| {
        number_base::toggle_bit(&text, base as u32, width as u32, bit as u32).map_or(text, Into::into)
    });

    api.on_url(|text| match url_tool::inspect(&text) {
        Ok(u) => UrlResult {
            cleaned: if u.cleaned == u.normalized { "".into() } else { u.cleaned.into() },
            rows: rows(vec![
                row("Host", u.host),
                row("Scheme", u.scheme),
                row("Port", u.port),
                row("User", u.username),
                row("Path", u.path),
                row("Fragment", u.fragment),
            ]),
            params: model(u.params.into_iter().map(|(k, v)| Row { label: k.into(), value: v.into() }).collect()),
            error: "".into(),
        },
        Err(e) => UrlResult { error: error(e), ..Default::default() },
    });
}
