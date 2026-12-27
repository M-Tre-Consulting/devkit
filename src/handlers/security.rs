// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

use devkit_core::i18n::tr;
use devkit_core::tools::security::{chmod, hash, jwt, password, uuid};
use devkit_ui::{AppWindow, HashResult, JwtResult, ListResult, SecretResult, SecurityApi};
use slint::{ComponentHandle, SharedString};

use super::{error, model, row, rows_result};

pub fn bind(ui: &AppWindow) {
    let api = ui.global::<SecurityApi>();

    api.on_hash(|text, algorithm| {
        let algorithm = hash::HashAlgorithm::from_index(algorithm);
        match hash::calculate(&hash::HashInput { input_text: text.into(), algorithm }) {
            Ok(h) => HashResult { hex: h.hex_digest.into(), base64: h.base64_digest.into(), error: "".into() },
            Err(e) => HashResult { error: error(e), ..Default::default() },
        }
    });

    api.on_uuid(|version, count, uppercase, hyphens| {
        let version = uuid::UuidVersion::from_index(version);
        match uuid::generate(&uuid::UuidInput { version, count: count.max(1) as u32, uppercase, hyphens }) {
            Ok(out) => ListResult {
                items: model(out.uuids.into_iter().map(SharedString::from).collect()),
                error: "".into(),
            },
            Err(e) => ListResult { error: error(e), ..Default::default() },
        }
    });

    api.on_jwt(|token| match jwt::decode_jwt(&jwt::JwtInput { token: token.into() }) {
        Ok(j) => {
            let (status, status_text) = match j.expiration_status {
                jwt::ExpirationStatus::Active => (1, "Not expired"),
                jwt::ExpirationStatus::Expired => (2, "Expired"),
                jwt::ExpirationStatus::NoExpirationClaim => (0, "This token never expires"),
                jwt::ExpirationStatus::Unknown => (0, "Expiry unknown"),
            };
            JwtResult {
                header: j.header_json.into(),
                payload: j.payload_json.into(),
                signature: j.signature.into(),
                algorithm: j.algorithm.into(),
                status,
                status_text: tr(status_text).into(),
                expires: if status == 0 { "".into() } else { j.expiration_time.into() },
                error: "".into(),
            }
        }
        Err(e) => JwtResult { error: error(e), ..Default::default() },
    });

    api.on_chmod(|mode| {
        let mode = mode.clamp(0, 0o7777) as u32;
        let octal = if mode > 0o777 { format!("{mode:04o}") } else { format!("{mode:03o}") };
        rows_result(chmod::calculate_permissions(&chmod::ChmodInput::Octal(octal)).map(|c| {
            vec![row("Octal", c.octal), row("Symbolic", c.symbolic), row("Command", c.command)]
        }))
    });
    api.on_chmod_parse(|text| {
        let text = text.trim();
        let valid = (3..=4).contains(&text.len()) && text.bytes().all(|b| (b'0'..=b'7').contains(&b));
        if valid { i32::from_str_radix(text, 8).unwrap_or(-1) } else { -1 }
    });

    api.on_secret(|kind, length, upper, digits, symbols, avoid_ambiguous| {
        let options = password::SecretOptions {
            kind: password::SecretKind::from_index(kind),
            length: length.max(1) as usize,
            upper,
            digits,
            symbols,
            avoid_ambiguous,
        };
        match password::generate(&options) {
            Ok(s) => SecretResult {
                value: s.value.into(),
                bits: s.entropy_bits.round() as i32,
                strength: password::strength(s.entropy_bits),
                error: "".into(),
            },
            Err(e) => SecretResult { error: error(e), ..Default::default() },
        }
    });
}
