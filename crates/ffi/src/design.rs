// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

use std::time::{SystemTime, UNIX_EPOCH};

use devkit_core::tools::design::{color, contrast, qrcode};

use crate::{fail, row, Result, Row};

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct ColorResult {
    pub hex: String,
    /// 0xRRGGBB.
    pub rgb: u32,
    pub rows: Vec<Row>,
    /// Light to dark, with the color itself in the middle.
    pub shades: Vec<u32>,
}

fn packed((r, g, b): (u8, u8, u8)) -> u32 {
    u32::from_be_bytes([0, r, g, b])
}

/// The color in any notation the converter reads, as 0xRRGGBB.
#[uniffi::export]
pub fn parse_rgb(text: String) -> Option<u32> {
    color::parse_to_rgb(&text, color::ColorFormat::Auto).ok().map(packed)
}

#[uniffi::export]
pub fn convert_color(text: String) -> Result<ColorResult> {
    let base = color::parse_to_rgb(&text, color::ColorFormat::Auto).map_err(fail)?;
    let c = color::parse_color(&text).map_err(fail)?;
    let shades = [0.8, 0.55, 0.3, 0.0, -0.3, -0.55, -0.8].map(|amount: f32| {
        let target = if amount > 0.0 { 255.0 } else { 0.0 };
        let mix = |v: u8| (v as f32 + (target - v as f32) * amount.abs()).round() as u8;
        packed((mix(base.0), mix(base.1), mix(base.2)))
    });
    Ok(ColorResult {
        rgb: packed(base),
        shades: shades.to_vec(),
        rows: vec![
            row("HEX", c.hex.clone()),
            row("RGB", c.rgb),
            row("HSL", c.hsl),
            row("HSV", c.hsv),
            row("CMYK", c.cmyk),
        ],
        hex: c.hex,
    })
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct ContrastCheck {
    pub label: String,
    pub requirement: String,
    pub pass: bool,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct ContrastResult {
    pub ratio: String,
    pub checks: Vec<ContrastCheck>,
}

#[uniffi::export]
pub fn check_contrast(foreground: String, background: String) -> Result<ContrastResult> {
    let c = contrast::calculate_ratio(&foreground, &background).map_err(fail)?;
    let check = |label: &str, requirement: &str, pass| ContrastCheck {
        label: label.into(),
        requirement: requirement.into(),
        pass,
    };
    Ok(ContrastResult {
        ratio: c.ratio_display,
        checks: vec![
            check("AA body text", "At least 4.5:1", c.aa_normal),
            check("AA large text", "At least 3:1", c.aa_large),
            check("AAA body text", "At least 7:1", c.aaa_normal),
            check("AAA large text", "At least 4.5:1", c.aaa_large),
            check("Icons and controls", "At least 3:1", c.ui_components),
        ],
    })
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct QrCode {
    pub size: u32,
    /// One byte per module, row by row: 1 is dark. No quiet zone.
    pub modules: Vec<u8>,
    pub payload: String,
}

fn qr(result: std::result::Result<qrcode::QrResult, String>) -> Result<QrCode> {
    let q = result.map_err(fail)?;
    Ok(QrCode {
        size: q.size as u32,
        modules: q.modules.into_iter().map(u8::from).collect(),
        payload: q.payload,
    })
}

#[uniffi::export]
pub fn qr_text(text: String) -> Result<QrCode> {
    qr(qrcode::generate_text_qr(&text))
}

/// `security`: WPA, WEP, open.
#[uniffi::export]
pub fn qr_wifi(network: String, password: String, security: i32, hidden: bool) -> Result<QrCode> {
    let security = match security {
        1 => qrcode::WifiAuthType::Wep,
        2 => qrcode::WifiAuthType::NoPass,
        _ => qrcode::WifiAuthType::Wpa,
    };
    qr(qrcode::generate_wifi_qr(&network, &password, security, hidden))
}

#[uniffi::export]
pub fn qr_totp(issuer: String, account: String, secret: String) -> Result<QrCode> {
    qr(qrcode::generate_totp_qr(&issuer, &account, &secret, unix_now()))
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct TotpCode {
    pub code: String,
    pub seconds_left: u32,
}

/// The code of a two-factor secret right now, if the secret is valid.
#[uniffi::export]
pub fn totp_code(secret: String) -> Option<TotpCode> {
    let (code, left) = qrcode::totp_now(&secret, unix_now()).ok()?;
    Some(TotpCode { code, seconds_left: left as u32 })
}

fn unix_now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()
}
