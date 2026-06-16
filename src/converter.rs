use std::fmt;

pub const MAX_HEX_DIGITS: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    ToBigEndian,
    ToLittleEndian,
}

impl Direction {
    pub fn parse(value: &str) -> Result<Self, ConvertError> {
        let normalized = value.to_ascii_lowercase();
        match normalized.as_str() {
            "be" | "big" => Ok(Self::ToBigEndian),
            "le" | "little" => Ok(Self::ToLittleEndian),
            _ => Err(ConvertError::UnknownDirection(value.to_string())),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum ConvertError {
    EmptyInput,
    MissingHexPrefix(String),
    EmptyHexDigits,
    OddHexDigits(usize),
    TooManyDigits(usize),
    InvalidHexDigit(char),
    UnknownDirection(String),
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
            Self::UnknownDirection(value) => {
                write!(formatter, "unknown direction {value:?}; use le or be")
            }
        }
    }
}

pub fn convert(input: &str, direction: Direction) -> Result<String, ConvertError> {
    let (value, digits) = parse_hex_literal(input)?;
    let byte_width = digits / 2;
    let swapped = match direction {
        Direction::ToBigEndian | Direction::ToLittleEndian => swap_bytes(value, byte_width),
    };
    Ok(format_hex(swapped, byte_width))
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

pub fn swap_bytes(value: u64, byte_width: usize) -> u64 {
    let mut result = 0_u64;
    let mut remaining = value;
    for _ in 0..byte_width {
        result = (result << 8) | (remaining & 0xff);
        remaining >>= 8;
    }
    result
}

pub fn format_hex(value: u64, byte_width: usize) -> String {
    let hex_width = byte_width * 2;
    format!("0x{:0width$x}", value, width = hex_width)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_four_byte_literal() {
        assert_eq!(parse_hex_literal("0x12345678").unwrap(), (0x12345678, 8));
    }

    #[test]
    fn accepts_uppercase_digits() {
        assert_eq!(parse_hex_literal("0xDEADBEEF").unwrap(), (0xdeadbeef, 8));
    }

    #[test]
    fn rejects_missing_prefix() {
        assert_eq!(
            parse_hex_literal("1234").unwrap_err(),
            ConvertError::MissingHexPrefix("1234".to_string())
        );
    }

    #[test]
    fn rejects_odd_digit_count() {
        assert_eq!(parse_hex_literal("0x123").unwrap_err(), ConvertError::OddHexDigits(3));
    }

    #[test]
    fn rejects_long_input() {
        assert_eq!(
            parse_hex_literal("0x1234567890abcdef0").unwrap_err(),
            ConvertError::TooManyDigits(17)
        );
    }

    #[test]
    fn rejects_bad_digit() {
        assert_eq!(parse_hex_literal("0x12g4").unwrap_err(), ConvertError::InvalidHexDigit('g'));
    }

    #[test]
    fn swaps_bytes_for_four_byte_value() {
        assert_eq!(swap_bytes(0x12345678, 4), 0x78563412);
    }

    #[test]
    fn preserves_leading_zero_byte() {
        assert_eq!(format_hex(swap_bytes(0x00123456, 4), 4), "0x56341200");
    }

    #[test]
    fn convert_to_little_endian() {
        assert_eq!(
            convert("0x12345678", Direction::ToLittleEndian).unwrap(),
            "0x78563412"
        );
    }

    #[test]
    fn convert_to_big_endian() {
        assert_eq!(
            convert("0x78563412", Direction::ToBigEndian).unwrap(),
            "0x12345678"
        );
    }

    #[test]
    fn parses_direction_aliases() {
        assert_eq!(Direction::parse("LE").unwrap(), Direction::ToLittleEndian);
        assert_eq!(Direction::parse("big").unwrap(), Direction::ToBigEndian);
    }

    #[test]
    fn rejects_unknown_direction() {
        assert_eq!(
            Direction::parse("middle").unwrap_err(),
            ConvertError::UnknownDirection("middle".to_string())
        );
    }
}
