// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

//! UUID Generator module stub.
//!
//! Provides generation of UUIDs across versions (v1 timestamp, v4 random, v7 Unix epoch time-ordered)
//! with batch generation and custom formatting options.

use uuid::Uuid;


/// Supported UUID versions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum UuidVersion {
    V1,
    #[default]
    V4,
    V7,
}

impl UuidVersion {
    pub fn from_index(index: i32) -> Self {
        match index {
            0 => UuidVersion::V1,
            1 => UuidVersion::V4,
            2 => UuidVersion::V7,
            _ => UuidVersion::V4,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            UuidVersion::V1 => "UUIDv1 (MAC & Time)",
            UuidVersion::V4 => "UUIDv4 (Random)",
            UuidVersion::V7 => "UUIDv7 (Epoch Time-Ordered)",
        }
    }
}

/// Input parameters for UUID generation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UuidInput {
    pub version: UuidVersion,
    pub count: u32,
    pub uppercase: bool,
    pub hyphens: bool,
}

/// Output list of generated UUIDs.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct UuidOutput {
    pub uuids: Vec<String>,
}

/// Errors that can occur during UUID generation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UuidError {
    InvalidCount(String),
    GenerationFailed(String),
}

impl std::fmt::Display for UuidError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidCount(m) | Self::GenerationFailed(m) => write!(f, "{m}"),
        }
    }
}

/// Generates a batch of UUIDs matching the requested version and format.
///
/// Accepts a UuidInput structure.
pub fn generate(input: &UuidInput) -> Result<UuidOutput, UuidError> {
    if input.count == 0 {
        return Ok(UuidOutput { uuids: Vec::new() });
    }

    let mut uuids = Vec::with_capacity(input.count as usize);
    let mut seen = std::collections::HashSet::with_capacity(input.count as usize);

    let max_attempts = (input.count as usize).saturating_mul(20).max(100);
    let mut attempts = 0;

    while uuids.len() < input.count as usize && attempts < max_attempts {
        attempts += 1;
        let raw_uuid = generate_uuid(&input.version)?;
        if seen.insert(raw_uuid.clone()) {
            let formatted = if input.hyphens {
                raw_uuid
            } else {
                raw_uuid.replace('-', "")
            };

            let final_uuid = if input.uppercase {
                formatted.to_uppercase()
            } else {
                formatted
            };
            uuids.push(final_uuid);
        }
    }

    if uuids.len() < input.count as usize {
        return Err(UuidError::GenerationFailed(
            "Could not generate requested number of unique UUIDs".to_string(),
        ));
    }

    Ok(UuidOutput { uuids })
}

/// Generates a single UUID given a version.
///
/// Accepts a UuidVersion enum.
fn generate_uuid(version: &UuidVersion) -> Result<String, UuidError> {
    // Generate UUID according to version
    let generated_uuid = match version {
        UuidVersion::V1 => {
            let seed = get_uuid_seed()?;
            Uuid::now_v1(&seed)
        }
        UuidVersion::V4 => Uuid::new_v4(),
        UuidVersion::V7 => Uuid::now_v7(),
    };

    Ok(generated_uuid.to_string())
}

/// Generates and returns a UUID seed value from platform-specific
/// requirements.
fn get_uuid_seed() -> Result<[u8; 6], UuidError> {
    #[cfg(target_os = "android")]
    {
        let android_id = get_android_id()?;
        let seed: [u8; 6] = android_id
            .as_bytes()
            .get(..6)
            .and_then(|bytes| <[u8; 6]>::try_from(bytes).ok())
            .ok_or_else(|| UuidError::GenerationFailed("Cannot retrieve Android ID".to_string()))?;

        Ok(seed)
    }

    // iOS hides the MAC address. RFC 9562 asks for a random node with the multicast bit set instead.
    #[cfg(target_os = "ios")]
    {
        let mut node = [0u8; 6];
        getrandom::fill(&mut node).map_err(|e| UuidError::GenerationFailed(e.to_string()))?;
        node[0] |= 1;
        Ok(node)
    }

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        let mac = get_mac_address()?;
        let seed: [u8; 6] = mac
            .as_bytes()
            .get(..6)
            .and_then(|bytes| <[u8; 6]>::try_from(bytes).ok())
            .ok_or_else(|| {
                UuidError::GenerationFailed("MAC address retrieval failed.".to_string())
            })?;

        Ok(seed)
    }
}

/// Retrieves the Android device ID via the platform bridge.
#[cfg(target_os = "android")]
fn get_android_id() -> Result<String, UuidError> {
    devkit_platform::get_android_id().map_err(|_| {
        UuidError::GenerationFailed("Could not get Android ID".to_string())
    })
}

/// Returns the system MAC address as a string.
#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn get_mac_address() -> Result<String, UuidError> {
    let address = match mac_address2::get_mac_address() {
        Ok(Some(mac)) => mac,
        Ok(None) => {
            return Err(UuidError::GenerationFailed(
                "Cannot read MAC address from system".to_string(),
            ))
        }
        Err(err) => return Err(UuidError::GenerationFailed(err.to_string())),
    };

    Ok(address.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn test_uuid_version_from_index() {
        assert_eq!(UuidVersion::from_index(0), UuidVersion::V1);
        assert_eq!(UuidVersion::from_index(1), UuidVersion::V4);
        assert_eq!(UuidVersion::from_index(2), UuidVersion::V7);
        assert_eq!(UuidVersion::from_index(-1), UuidVersion::V4);
        assert_eq!(UuidVersion::from_index(3), UuidVersion::V4);
        assert_eq!(UuidVersion::from_index(99), UuidVersion::V4);
    }

    #[test]
    fn test_uuid_version_as_str() {
        assert_eq!(UuidVersion::V1.as_str(), "UUIDv1 (MAC & Time)");
        assert_eq!(UuidVersion::V4.as_str(), "UUIDv4 (Random)");
        assert_eq!(UuidVersion::V7.as_str(), "UUIDv7 (Epoch Time-Ordered)");
    }

    #[test]
    fn test_uuid_version_default() {
        assert_eq!(UuidVersion::default(), UuidVersion::V4);
    }

    #[test]
    fn test_generate_v4() {
        let input = UuidInput {
            version: UuidVersion::V4,
            count: 3,
            uppercase: false,
            hyphens: true,
        };
        let res = generate(&input).unwrap();
        assert_eq!(res.uuids.len(), 3);

        for uuid_str in &res.uuids {
            assert_eq!(uuid_str.len(), 36);
            let parsed = Uuid::parse_str(uuid_str).expect("Valid UUID string");
            assert_eq!(parsed.get_version(), Some(uuid::Version::Random));
            assert_eq!(uuid_str, &uuid_str.to_lowercase());
        }

        let set: HashSet<_> = res.uuids.into_iter().collect();
        assert_eq!(set.len(), 3);
    }

    #[test]
    fn test_generate_v7() {
        let input = UuidInput {
            version: UuidVersion::V7,
            count: 5,
            uppercase: false,
            hyphens: true,
        };
        let res = generate(&input).unwrap();
        println!("V7 UUIDS: {:#?}", res.uuids);
        assert_eq!(res.uuids.len(), 5);

        for uuid_str in &res.uuids {
            assert_eq!(uuid_str.len(), 36);
            let parsed = Uuid::parse_str(uuid_str).expect("Valid UUID string");
            assert_eq!(parsed.get_version(), Some(uuid::Version::SortRand));
        }

        let set: HashSet<_> = res.uuids.into_iter().collect();
        assert_eq!(set.len(), 5);
    }

    #[test]
    fn test_generate_v1() {
        let input = UuidInput {
            version: UuidVersion::V1,
            count: 2,
            uppercase: false,
            hyphens: true,
        };
        if let Ok(res) = generate(&input) {
            assert_eq!(res.uuids.len(), 2);
            for uuid_str in &res.uuids {
                assert_eq!(uuid_str.len(), 36);
                let parsed = Uuid::parse_str(uuid_str).expect("Valid UUID string");
                assert_eq!(parsed.get_version(), Some(uuid::Version::Mac));
            }
        }
    }

    #[test]
    fn test_v1_batch() {
        let input = UuidInput {
            version: UuidVersion::V1,
            count: 5,
            uppercase: false,
            hyphens: true,
        };
        let res = generate(&input).unwrap();
        println!("V1 UUIDS: {:#?}", res.uuids);
        let set: HashSet<_> = res.uuids.into_iter().collect();
        assert_eq!(set.len(), 5);
    }

    #[test]
    fn test_generate_without_hyphens() {
        let input = UuidInput {
            version: UuidVersion::V4,
            count: 2,
            uppercase: false,
            hyphens: false,
        };
        let res = generate(&input).unwrap();
        assert_eq!(res.uuids.len(), 2);

        for uuid_str in &res.uuids {
            assert_eq!(uuid_str.len(), 32);
            assert!(!uuid_str.contains('-'));
            assert!(uuid_str.chars().all(|c| c.is_ascii_hexdigit()));
            let parsed = Uuid::parse_str(uuid_str).expect("Valid hex UUID string");
            assert_eq!(parsed.get_version(), Some(uuid::Version::Random));
        }
    }

    #[test]
    fn test_generate_uppercase() {
        let input = UuidInput {
            version: UuidVersion::V4,
            count: 2,
            uppercase: true,
            hyphens: true,
        };
        let res = generate(&input).unwrap();
        assert_eq!(res.uuids.len(), 2);

        for uuid_str in &res.uuids {
            assert_eq!(uuid_str.len(), 36);
            assert_eq!(uuid_str, &uuid_str.to_uppercase());
            let parsed = Uuid::parse_str(uuid_str).expect("Valid UUID string");
            assert_eq!(parsed.get_version(), Some(uuid::Version::Random));
        }
    }

    #[test]
    fn test_generate_uppercase_no_hyphens() {
        let input = UuidInput {
            version: UuidVersion::V7,
            count: 2,
            uppercase: true,
            hyphens: false,
        };
        let res = generate(&input).unwrap();
        assert_eq!(res.uuids.len(), 2);

        for uuid_str in &res.uuids {
            assert_eq!(uuid_str.len(), 32);
            assert!(!uuid_str.contains('-'));
            assert_eq!(uuid_str, &uuid_str.to_uppercase());
            let parsed = Uuid::parse_str(uuid_str).expect("Valid UUID string");
            assert_eq!(parsed.get_version(), Some(uuid::Version::SortRand));
        }
    }

    #[test]
    fn test_generate_zero_count() {
        let input = UuidInput {
            version: UuidVersion::V4,
            count: 0,
            uppercase: false,
            hyphens: true,
        };
        let res = generate(&input).unwrap();
        assert!(res.uuids.is_empty());
    }

    #[test]
    fn test_generate_batch() {
        let input = UuidInput {
            version: UuidVersion::V4,
            count: 20,
            uppercase: false,
            hyphens: true,
        };
        let res = generate(&input).unwrap();
        assert_eq!(res.uuids.len(), 20);
        let set: HashSet<_> = res.uuids.into_iter().collect();
        assert_eq!(set.len(), 20);
    }

    #[test]
    fn test_batch_uniqueness_all_versions() {
        for version in [UuidVersion::V1, UuidVersion::V4, UuidVersion::V7] {
            let input = UuidInput {
                version,
                count: 10,
                uppercase: false,
                hyphens: true,
            };
            if let Ok(res) = generate(&input) {
                assert_eq!(res.uuids.len(), 10);
                let set: HashSet<_> = res.uuids.into_iter().collect();
                assert_eq!(set.len(), 10, "Duplicate UUID generated for {:?}", version);
            }
        }
    }
}
