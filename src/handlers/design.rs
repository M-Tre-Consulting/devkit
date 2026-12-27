// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

use std::time::{SystemTime, UNIX_EPOCH};

use devkit_core::i18n::tr;
use devkit_core::tools::design::{color, contrast, qrcode};
use devkit_ui::{AppWindow, ColorResult, ContrastCheck, ContrastResult, DesignApi, QrResult, TotpCode};
use slint::{Color, ComponentHandle, SharedString};

use super::{error, model, row, rows};

pub fn bind(ui: &AppWindow) {
    let api = ui.global::<DesignApi>();

    api.on_color(|text| match color_result(&text) {
        Ok(result) => result,
        Err(e) => ColorResult { error: error(e), ..Default::default() },
    });

    api.on_contrast(|foreground, background| {
        let parsed = (rgb(&foreground), rgb(&background));
        match (parsed, contrast::calculate_ratio(&foreground, &background)) {
            ((Ok(fg), Ok(bg)), Ok(c)) => {
                let check = |label: &str, requirement: &str, pass| ContrastCheck {
                    label: tr(label).into(),
                    requirement: tr(requirement).into(),
                    pass,
                };
                ContrastResult {
                    foreground: ui_color(fg),
                    background: ui_color(bg),
                    ratio: c.ratio_display.into(),
                    checks: model(vec![
                        check("AA body text", "At least 4.5:1", c.aa_normal),
                        check("AA large text", "At least 3:1, from 24 px or bold 19 px", c.aa_large),
                        check("AAA body text", "At least 7:1", c.aaa_normal),
                        check("AAA large text", "At least 4.5:1", c.aaa_large),
                        check("Icons and controls", "At least 3:1", c.ui_components),
                    ]),
                    error: "".into(),
                }
            }
            (_, Err(e)) => ContrastResult { error: error(e), ..Default::default() },
            ((Err(e), _) | (_, Err(e)), _) => ContrastResult { error: error(e), ..Default::default() },
        }
    });

    api.on_qr_text(|text| qr_result(qrcode::generate_text_qr(&text)));
    api.on_qr_wifi(|ssid, password, auth, hidden| {
        let auth = match auth {
            1 => qrcode::WifiAuthType::Wep,
            2 => qrcode::WifiAuthType::NoPass,
            _ => qrcode::WifiAuthType::Wpa,
        };
        qr_result(qrcode::generate_wifi_qr(&ssid, &password, auth, hidden))
    });
    api.on_qr_totp(|issuer, account, secret| {
        qr_result(qrcode::generate_totp_qr(&issuer, &account, &secret, unix_now()))
    });
    api.on_totp(|secret| match qrcode::totp_now(&secret, unix_now()) {
        Ok((code, remaining)) => TotpCode { code: code.into(), remaining: remaining as i32 },
        Err(_) => TotpCode::default(),
    });
}

fn unix_now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()
}

fn rgb(text: &str) -> Result<(u8, u8, u8), color::ColorError> {
    color::parse_to_rgb(text, color::ColorFormat::Auto)
}

fn ui_color((r, g, b): (u8, u8, u8)) -> Color {
    Color::from_rgb_u8(r, g, b)
}

fn color_result(text: &str) -> Result<ColorResult, color::ColorError> {
    let base = rgb(text)?;
    let c = color::parse_color(text)?;
    // From 80% towards white to 80% towards black, with the colour itself in the middle.
    let shades: Vec<(u8, u8, u8)> = [0.8, 0.55, 0.3, 0.0, -0.3, -0.55, -0.8]
        .map(|amount: f32| {
            let target = if amount > 0.0 { 255.0 } else { 0.0 };
            let mix = |v: u8| (v as f32 + (target - v as f32) * amount.abs()).round() as u8;
            (mix(base.0), mix(base.1), mix(base.2))
        })
        .to_vec();
    let on_white = contrast::calculate_ratio(&c.hex, "#FFFFFF").map(|r| r.ratio).unwrap_or(1.0);
    Ok(ColorResult {
        preview: ui_color(base),
        on_preview: if on_white >= 4.5 { Color::from_rgb_u8(255, 255, 255) } else { Color::from_rgb_u8(0, 0, 0) },
        shade_names: model(shades.iter().map(|(r, g, b)| SharedString::from(format!("#{r:02X}{g:02X}{b:02X}"))).collect()),
        shades: model(shades.into_iter().map(ui_color).collect()),
        hex: c.hex.as_str().into(),
        rows: rows(vec![row("HEX", c.hex), row("RGB", c.rgb), row("HSL", c.hsl), row("HSV", c.hsv), row("CMYK", c.cmyk)]),
        error: "".into(),
    })
}

fn qr_result(result: Result<qrcode::QrResult, String>) -> QrResult {
    match result {
        Ok(qr) => QrResult { code: qr_image(&qr), payload: qr.payload.into(), error: "".into() },
        Err(e) => QrResult { error: error(e), ..Default::default() },
    }
}

/// One pixel per module with the four-module quiet zone scanners expect. The UI scales it up.
fn qr_image(qr: &qrcode::QrResult) -> slint::Image {
    const QUIET: usize = 4;
    let side = qr.size + 2 * QUIET;
    let mut buffer = slint::SharedPixelBuffer::<slint::Rgb8Pixel>::new(side as u32, side as u32);
    let pixels = buffer.make_mut_slice();
    pixels.fill(slint::Rgb8Pixel::new(255, 255, 255));
    for (i, _) in qr.modules.iter().enumerate().filter(|(_, dark)| **dark) {
        pixels[(i / qr.size + QUIET) * side + i % qr.size + QUIET] = slint::Rgb8Pixel::new(0, 0, 0);
    }
    slint::Image::from_rgb8(buffer)
}
