// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

//! Material 3 Expressive colour schemes, computed with Google's HCT colour system
//! (`material-colors` is a port of material-color-utilities).

use material_colors::blend::harmonize;
use material_colors::color::Rgb;
use material_colors::dynamic_color::{DynamicScheme, Platform, SpecVersion, Variant};
use material_colors::hct::Hct;
use material_colors::palette::TonalPalette;

/// `0xRRGGBB`.
pub type Color = u32;

/// The brand teal, used when wallpaper colours are off or unavailable.
const BRAND: Color = 0x2C7A66;

/// Source colours of the five tool categories, in `catalog::Category` order. They are shifted
/// towards the primary colour, so they stay distinct yet fit any wallpaper.
const CATEGORY_SOURCES: [Color; 5] = [0x00A37A, 0xE8603C, 0xE0A100, 0x4A74E8, 0xD0479A];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Accent {
    pub color: Color,
    pub container: Color,
    pub on_container: Color,
}

/// Material colour roles. See <https://m3.material.io/styles/color/roles>.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scheme {
    pub surface: Color,
    pub surface_container_low: Color,
    pub surface_container: Color,
    pub surface_container_high: Color,
    pub surface_container_highest: Color,
    pub surface_bright: Color,
    pub on_surface: Color,
    pub on_surface_variant: Color,
    pub outline: Color,
    pub outline_variant: Color,
    pub inverse_surface: Color,
    pub inverse_on_surface: Color,
    pub primary: Color,
    pub on_primary: Color,
    pub primary_container: Color,
    pub on_primary_container: Color,
    pub secondary: Color,
    pub secondary_container: Color,
    pub on_secondary_container: Color,
    pub tertiary_container: Color,
    pub on_tertiary_container: Color,
    pub error: Color,
    pub error_container: Color,
    pub on_error_container: Color,
    pub success: Accent,
    pub warning: Accent,
    pub categories: [Accent; 5],
}

fn accent(source: Color, primary: Rgb, dark: bool) -> Accent {
    let hct = Hct::new(harmonize(Rgb::from_u32(source), primary));
    let palette = TonalPalette::of(hct.get_hue(), hct.get_chroma().max(40.0));
    // Dark containers at full chroma glow more than the text on them.
    let containers = TonalPalette::of(hct.get_hue(), if dark { 40.0 } else { palette.chroma() });
    // Tones of the M3 accent roles: 40/90/10 in light, 80/30/90 in dark.
    let [color, container, on_container] = if dark { [80, 30, 90] } else { [40, 90, 10] };
    Accent {
        color: palette.tone(color).as_u32(),
        container: containers.tone(container).as_u32(),
        on_container: palette.tone(on_container).as_u32(),
    }
}

/// Scheme for a seed colour, or the brand scheme when `seed` is `None`.
pub fn scheme(seed: Option<(u8, u8, u8)>, dark: bool, pure_black: bool) -> Scheme {
    let source = Hct::new(seed.map_or(Rgb::from_u32(BRAND), |(r, g, b)| Rgb::new(r, g, b)));
    let build = |v| DynamicScheme::from_spec(source, v, dark, None, Platform::Phone, SpecVersion::Spec2025);
    // TonalSpot is what the system uses for wallpaper colours. The brand scheme has the livelier
    // Expressive accents on the same quiet surfaces.
    let mut s = build(Variant::TonalSpot);
    if seed.is_none() {
        let expressive = build(Variant::Expressive);
        s.primary_palette = expressive.primary_palette;
        s.secondary_palette = expressive.secondary_palette;
        s.tertiary_palette = expressive.tertiary_palette;
    }
    let neutral = |tone| s.neutral_palette.tone(tone).as_u32();
    let black = dark && pure_black;
    let c = |rgb: Rgb| rgb.as_u32();
    Scheme {
        surface: if black { 0 } else { c(s.surface()) },
        surface_container_low: if black { 0 } else { c(s.surface_container_low()) },
        surface_container: if black { 0 } else { c(s.surface_container()) },
        surface_container_high: if black { neutral(12) } else { c(s.surface_container_high()) },
        surface_container_highest: if black { neutral(17) } else { c(s.surface_container_highest()) },
        surface_bright: if black { neutral(10) } else { c(s.surface_bright()) },
        on_surface: c(s.on_surface()),
        on_surface_variant: c(s.on_surface_variant()),
        outline: c(s.outline()),
        outline_variant: c(s.outline_variant()),
        inverse_surface: c(s.inverse_surface()),
        inverse_on_surface: c(s.inverse_on_surface()),
        primary: c(s.primary()),
        on_primary: c(s.on_primary()),
        primary_container: c(s.primary_container()),
        on_primary_container: c(s.on_primary_container()),
        secondary: c(s.secondary()),
        secondary_container: c(s.secondary_container()),
        on_secondary_container: c(s.on_secondary_container()),
        tertiary_container: c(s.tertiary_container()),
        on_tertiary_container: c(s.on_tertiary_container()),
        error: c(s.error()),
        error_container: c(s.error_container()),
        on_error_container: c(s.on_error_container()),
        success: accent(0x2E9E4F, s.primary(), dark),
        warning: accent(0xE0A100, s.primary(), dark),
        categories: CATEGORY_SOURCES.map(|source| accent(source, s.primary(), dark)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn luminance(c: Color) -> f64 {
        let ch = |shift: u32| {
            let v = ((c >> shift) & 0xFF) as f64 / 255.0;
            if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * ch(16) + 0.7152 * ch(8) + 0.0722 * ch(0)
    }

    fn contrast(a: Color, b: Color) -> f64 {
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    /// Text must be readable in every theme, whatever the wallpaper.
    #[test]
    fn every_scheme_is_readable() {
        for seed in [None, Some((255, 0, 0)), Some((0, 0, 255)), Some((250, 230, 20)), Some((128, 128, 128))] {
            for (dark, black) in [(false, false), (true, false), (true, true)] {
                let s = scheme(seed, dark, black);
                let mut pairs = vec![
                    (s.on_surface, s.surface_container),
                    (s.on_surface, s.surface_bright),
                    (s.on_surface_variant, s.surface_bright),
                    (s.on_surface_variant, s.surface_container),
                    (s.on_primary, s.primary),
                    (s.on_primary_container, s.primary_container),
                    (s.on_secondary_container, s.secondary_container),
                    (s.on_error_container, s.error_container),
                    (s.inverse_on_surface, s.inverse_surface),
                    (s.primary, s.surface_bright),
                ];
                for a in s.categories.iter().chain([&s.success, &s.warning]) {
                    pairs.push((a.on_container, a.container));
                    pairs.push((a.color, s.surface_bright));
                }
                for (i, (fg, bg)) in pairs.into_iter().enumerate() {
                    let ratio = contrast(fg, bg);
                    assert!(ratio >= 4.5, "pair {i}: {fg:06x} on {bg:06x} is {ratio:.2} ({seed:?} dark={dark} black={black})");
                }
            }
        }
    }

    #[test]
    fn pure_black_is_black() {
        assert_eq!(scheme(None, true, true).surface_container, 0);
    }
}
