use std::fmt;

pub const MAX_HEX_DIGITS: usize = 16;

#[derive(Debug, PartialEq, Eq)]
pub enum ConvertError {
    EmptyInput,
    MissingHexPrefix(String),
    EmptyHexDigits,
    OddHexDigits(usize),
    TooManyDigits(usize),
    InvalidHexDigit(char),
}

impl fmt::Display for ConvertError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyInput => write!(formatter, "input is empty"),
            Self::MissingHexPrefix(value) => write!(formatter, "missing 0x prefix in {value:?}"),
            Self::EmptyHexDigits => write!(formatter, "hex value is empty"),
            Self::OddHexDigits(count) => {
                write!(formatter, "hex value has {count} digits; an even count is required")
            }
            Self::TooManyDigits(count) => {
                write!(formatter, "hex value has {count} digits; at most {MAX_HEX_DIGITS} are supported")
            }
            Self::InvalidHexDigit(digit) => write!(formatter, "invalid hex digit {digit:?}"),
        }
    }
}

pub fn parse_hex_literal(input: &str) -> Result<(u64, usize), ConvertError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(ConvertError::EmptyInput);
    }

    let digits = trimmed
        .strip_prefix("0x")
        .or_else(|| trimmed.strip_prefix("0X"))
        .ok_or_else(|| ConvertError::MissingHexPrefix(trimmed.to_string()))?;

    if digits.is_empty() {
        return Err(ConvertError::EmptyHexDigits);
    }
    if digits.len() > MAX_HEX_DIGITS {
        return Err(ConvertError::TooManyDigits(digits.len()));
    }
    if digits.len() % 2 != 0 {
        return Err(ConvertError::OddHexDigits(digits.len()));
    }

    let mut value = 0_u64;
    for character in digits.chars() {
        let digit = character
            .to_digit(16)
            .ok_or(ConvertError::InvalidHexDigit(character))?;
        value = (value << 4) | u64::from(digit);
    }

    Ok((value, digits.len()))
}
