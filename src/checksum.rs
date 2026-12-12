use crate::keccak::keccak256;
use std::error::Error;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AddressError {
    MissingPrefix,
    BadLength(usize),
    NonHex(char),
}

impl fmt::Display for AddressError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AddressError::MissingPrefix => write!(f, "address must start with 0x"),
            AddressError::BadLength(len) => write!(f, "address body must be 40 hex characters, got {len}"),
            AddressError::NonHex(ch) => write!(f, "address contains non-hex character {ch:?}"),
        }
    }
}

impl Error for AddressError {}

pub fn checksum_address(input: &str) -> Result<String, AddressError> {
    let hex = input
        .strip_prefix("0x")
        .or_else(|| input.strip_prefix("0X"))
        .ok_or(AddressError::MissingPrefix)?;

    if hex.len() != 40 {
        return Err(AddressError::BadLength(hex.len()));
    }

    for ch in hex.chars() {
        if !ch.is_ascii_hexdigit() {
            return Err(AddressError::NonHex(ch));
        }
    }

    let lower = hex.to_ascii_lowercase();
    let digest = keccak256(lower.as_bytes());
    let mut output = String::with_capacity(42);
    output.push_str("0x");

    for (index, ch) in lower.chars().enumerate() {
        if ch.is_ascii_digit() {
            output.push(ch);
            continue;
        }
        let byte = digest[index / 2];
        let nibble = if index % 2 == 0 { byte >> 4 } else { byte & 0x0f };
        if nibble >= 8 {
            output.push(ch.to_ascii_uppercase());
        } else {
            output.push(ch);
        }
    }

    Ok(output)
}

pub fn verify_address(input: &str) -> Result<bool, AddressError> {
    let checksummed = checksum_address(input)?;
    Ok(input == checksummed)
}
