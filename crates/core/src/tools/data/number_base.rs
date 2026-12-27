// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

//! Number base converter: binary, octal, decimal and hexadecimal views of one 64-bit value,
//! including its two's complement interpretation at a chosen width.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NumberOutput {
    pub binary: String,
    pub octal: String,
    pub decimal: String,
    pub signed: String,
    pub hex: String,
    /// Most significant bit first, exactly `width` entries.
    pub bits: Vec<bool>,
}

/// Parse `input` (base 0 = detect from the 0x / 0b / 0o prefix) and render it at `width` bits.
pub fn convert(input: &str, base: u32, width: u32) -> Result<NumberOutput, String> {
    Ok(render(parse(input, base, width)?, width))
}

/// Flip one bit (0 = least significant) and return the new value as plain decimal.
pub fn toggle_bit(input: &str, base: u32, width: u32, bit: u32) -> Result<String, String> {
    if bit >= width {
        return Err(format!("Bit {bit} is outside a {width}-bit value"));
    }
    let value = parse(input, base, width)? ^ (1u64 << bit);
    Ok(match base {
        2 => format!("{value:b}"),
        8 => format!("{value:o}"),
        16 => format!("{value:x}"),
        0 if input.trim().to_ascii_lowercase().starts_with("0x") => format!("0x{value:x}"),
        0 if input.trim().to_ascii_lowercase().starts_with("0b") => format!("0b{value:b}"),
        0 if input.trim().to_ascii_lowercase().starts_with("0o") => format!("0o{value:o}"),
        _ => value.to_string(),
    })
}

fn mask(width: u32) -> u64 {
    if width >= 64 { u64::MAX } else { (1u64 << width) - 1 }
}

fn parse(input: &str, base: u32, width: u32) -> Result<u64, String> {
    if !matches!(width, 8 | 16 | 32 | 64) {
        return Err(format!("Unsupported width: {width} bits"));
    }
    let cleaned: String = input
        .trim()
        .chars()
        .filter(|c| !matches!(c, '_' | ' ' | ','))
        .collect::<String>()
        .to_ascii_lowercase();
    let (negative, body) = match cleaned.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, cleaned.as_str()),
    };
    let (radix, digits) = match (base, body.get(..2)) {
        (0 | 16, Some("0x")) => (16, &body[2..]),
        (0 | 2, Some("0b")) => (2, &body[2..]),
        (0 | 8, Some("0o")) => (8, &body[2..]),
        (0, _) => (10, body),
        (b, _) => (b, body),
    };
    if digits.is_empty() {
        return Err("Enter a number".into());
    }
    if let Some(bad) = digits.chars().find(|c| !c.is_digit(radix)) {
        return Err(format!("'{bad}' is not a base {radix} digit"));
    }
    let too_big = || format!("Value does not fit in {width} bits");
    let magnitude = u64::from_str_radix(digits, radix).map_err(|_| too_big())?;
    if negative {
        if magnitude > 1u64 << (width - 1) {
            return Err(too_big());
        }
        return Ok(magnitude.wrapping_neg() & mask(width));
    }
    if magnitude > mask(width) {
        return Err(too_big());
    }
    Ok(magnitude)
}

fn group(digits: &str, size: usize, sep: char) -> String {
    let mut out = String::with_capacity(digits.len() + digits.len() / size);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % size == 0 {
            out.push(sep);
        }
        out.push(c);
    }
    out
}

fn render(value: u64, width: u32) -> NumberOutput {
    let shift = 64 - width;
    let signed = ((value << shift) as i64) >> shift;
    let binary = format!("{value:b}");
    let padded = format!("{:0>1$}", binary, binary.len().div_ceil(4) * 4);
    NumberOutput {
        binary: group(&padded, 4, ' '),
        octal: format!("{value:o}"),
        decimal: value.to_string(),
        signed: signed.to_string(),
        hex: format!("{value:X}"),
        bits: (0..width).rev().map(|i| value >> i & 1 == 1).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_between_bases() {
        let r = convert("255", 10, 32).unwrap();
        assert_eq!((r.hex.as_str(), r.octal.as_str(), r.binary.as_str()), ("FF", "377", "1111 1111"));
        assert_eq!(convert("0xDEAD_BEEF", 0, 32).unwrap().decimal, "3735928559");
        assert_eq!(convert("0b1010", 0, 8).unwrap().decimal, "10");
        // "0b1" is a valid hex number when the base is explicitly 16.
        assert_eq!(convert("0b1", 16, 32).unwrap().decimal, "177");
    }

    #[test]
    fn handles_twos_complement() {
        assert_eq!(convert("-1", 10, 8).unwrap().hex, "FF");
        assert_eq!(convert("ff", 16, 8).unwrap().signed, "-1");
        assert_eq!(convert("-128", 10, 8).unwrap().decimal, "128");
        assert!(convert("-129", 10, 8).is_err());
        assert_eq!(convert("-9223372036854775808", 10, 64).unwrap().signed, "-9223372036854775808");
        assert_eq!(convert("18446744073709551615", 10, 64).unwrap().signed, "-1");
    }

    #[test]
    fn rejects_bad_input() {
        for (s, b) in [("", 10), ("12", 2), ("0x", 0), ("xyz", 16), ("é1", 0)] {
            assert!(convert(s, b, 32).is_err(), "{s}");
        }
        assert!(convert("256", 10, 8).is_err());
    }

    #[test]
    fn toggles_bits() {
        assert_eq!(toggle_bit("0", 10, 8, 3).unwrap(), "8");
        assert_eq!(toggle_bit("0xF", 0, 8, 0).unwrap(), "0xe");
        assert!(toggle_bit("0", 10, 8, 8).is_err());
    }
}
