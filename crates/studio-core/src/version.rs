// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

use std::fmt;

use crate::Error;

/// Version of a library format or API: `MAJOR.MINOR`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Version {
    pub major: u32,
    pub minor: u32,
}

impl Version {
    /// Parses `MAJOR.MINOR`: only digits, no leading zeros.
    pub fn parse(text: &str) -> Result<Self, Error> {
        text.split_once('.')
            .and_then(|(major, minor)| {
                Some(Self {
                    major: parse_number(major)?,
                    minor: parse_number(minor)?,
                })
            })
            .ok_or_else(|| Error::InvalidVersion {
                text: text.to_string(),
            })
    }

    /// Accepts only versions with the MAJOR number `supported`.
    pub fn require_major(self, supported: u32) -> Result<Self, Error> {
        if self.major == supported {
            Ok(self)
        } else {
            Err(Error::UnsupportedMajor {
                version: self,
                supported,
            })
        }
    }
}

/// Stricter than `u32::from_str`, which accepts "+1" and "01".
fn parse_number(text: &str) -> Option<u32> {
    let digits = text.bytes().all(|byte| byte.is_ascii_digit());
    let leading_zero = text.len() > 1 && text.starts_with('0');
    if digits && !leading_zero {
        text.parse().ok()
    } else {
        None
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.major, self.minor)
    }
}
