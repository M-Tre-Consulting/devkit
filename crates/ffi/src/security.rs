// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

use std::fs::File;

use devkit_core::tools::security::{chmod, hash, jwt, password, uuid};

use crate::{fail, row, Result, Row};

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct Digest {
    pub hex: String,
    pub base64: String,
}

impl From<hash::HashOutput> for Digest {
    fn from(h: hash::HashOutput) -> Self {
        Digest { hex: h.hex_digest, base64: h.base64_digest }
    }
}

/// `algorithm`: MD5, SHA-1, SHA-256, SHA-512, BLAKE2b, BLAKE3.
#[uniffi::export]
pub fn hash_text(text: String, algorithm: i32) -> Result<Digest> {
    let algorithm = hash::HashAlgorithm::from_index(algorithm);
    hash::calculate(&hash::HashInput { input_text: text, algorithm }).map(Digest::from).map_err(fail)
}

/// Blocking: reads the whole file, a piece at a time.
#[uniffi::export]
pub fn hash_file(path: String, algorithm: i32) -> Result<Digest> {
    let file = File::open(path).map_err(|e| fail(format!("The file cannot be opened: {e}")))?;
    hash::calculate_reader(file, hash::HashAlgorithm::from_index(algorithm)).map(Digest::from).map_err(fail)
}

/// `version`: v1, v4, v7.
#[uniffi::export]
pub fn generate_uuids(version: i32, count: u32, uppercase: bool, hyphens: bool) -> Result<Vec<String>> {
    let version = uuid::UuidVersion::from_index(version);
    uuid::generate(&uuid::UuidInput { version, count: count.max(1), uppercase, hyphens })
        .map(|o| o.uuids)
        .map_err(fail)
}

#[derive(Debug, Clone, Copy, PartialEq, uniffi::Enum)]
pub enum TokenExpiry {
    Valid,
    Expired,
    Never,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct JwtResult {
    pub header: String,
    pub payload: String,
    pub signature: String,
    pub algorithm: String,
    pub expiry: TokenExpiry,
    pub expires: String,
}

#[uniffi::export]
pub fn decode_jwt(token: String) -> Result<JwtResult> {
    let j = jwt::decode_jwt(&jwt::JwtInput { token }).map_err(fail)?;
    Ok(JwtResult {
        header: j.header_json,
        payload: j.payload_json,
        signature: j.signature,
        algorithm: j.algorithm,
        expiry: match j.expiration_status {
            jwt::ExpirationStatus::Active => TokenExpiry::Valid,
            jwt::ExpirationStatus::Expired => TokenExpiry::Expired,
            jwt::ExpirationStatus::NoExpirationClaim => TokenExpiry::Never,
            jwt::ExpirationStatus::Unknown => TokenExpiry::Unknown,
        },
        expires: j.expiration_time,
    })
}

/// Octal, symbolic and command for permission bits such as 0o755.
#[uniffi::export]
pub fn chmod_rows(mode: u32) -> Vec<Row> {
    let mode = mode & 0o7777;
    let octal = if mode > 0o777 { format!("{mode:04o}") } else { format!("{mode:03o}") };
    chmod::calculate_permissions(&chmod::ChmodInput::Octal(octal))
        .map(|c| vec![row("Octal", c.octal), row("Symbolic", c.symbolic), row("Command", c.command)])
        .unwrap_or_default()
}

/// The bits of three or four octal digits.
#[uniffi::export]
pub fn parse_chmod(text: String) -> Option<u32> {
    let text = text.trim();
    let valid = (3..=4).contains(&text.len()) && text.bytes().all(|b| (b'0'..=b'7').contains(&b));
    valid.then(|| u32::from_str_radix(text, 8).ok()).flatten()
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct SecretRequest {
    /// Password, passphrase, hex token, Base64 token.
    pub kind: i32,
    /// Characters, words or bytes, depending on the kind.
    pub length: u32,
    pub upper: bool,
    pub digits: bool,
    pub symbols: bool,
    pub avoid_ambiguous: bool,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct Secret {
    pub value: String,
    pub entropy_bits: i32,
    /// 0 weak, 1 fair, 2 strong, 3 excellent.
    pub strength: i32,
}

#[uniffi::export]
pub fn generate_secret(request: SecretRequest) -> Result<Secret> {
    let s = password::generate(&password::SecretOptions {
        kind: password::SecretKind::from_index(request.kind),
        length: request.length.max(1) as usize,
        upper: request.upper,
        digits: request.digits,
        symbols: request.symbols,
        avoid_ambiguous: request.avoid_ambiguous,
    })
    .map_err(fail)?;
    Ok(Secret {
        value: s.value,
        entropy_bits: s.entropy_bits.round() as i32,
        strength: password::strength(s.entropy_bits),
    })
}
