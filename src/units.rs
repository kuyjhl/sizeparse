use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    B,
    KB,
    MB,
    GB,
    TB,
    KiB,
    MiB,
    GiB,
    TiB,
}

impl Unit {
    pub fn multiplier(self) -> u128 {
        match self {
            Unit::B => 1,
            Unit::KB => 1_000,
            Unit::MB => 1_000_000,
            Unit::GB => 1_000_000_000,
            Unit::TB => 1_000_000_000_000,
            Unit::KiB => 1_024,
            Unit::MiB => 1_048_576,
            Unit::GiB => 1_073_741_824,
            Unit::TiB => 1_099_511_627_776,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Unit::B => "B",
            Unit::KB => "KB",
            Unit::MB => "MB",
            Unit::GB => "GB",
            Unit::TB => "TB",
            Unit::KiB => "KiB",
            Unit::MiB => "MiB",
            Unit::GiB => "GiB",
            Unit::TiB => "TiB",
        }
    }

    pub fn from_label(label: &str) -> Option<Unit> {
        match label.trim().to_ascii_lowercase().as_str() {
            "b" | "byte" | "bytes" => Some(Unit::B),
            "kb" | "kilobyte" | "kilobytes" => Some(Unit::KB),
            "mb" | "megabyte" | "megabytes" => Some(Unit::MB),
            "gb" | "gigabyte" | "gigabytes" => Some(Unit::GB),
            "tb" | "terabyte" | "terabytes" => Some(Unit::TB),
            "kib" | "kibibyte" | "kibibytes" => Some(Unit::KiB),
            "mib" | "mebibyte" | "mebibytes" => Some(Unit::MiB),
            "gib" | "gibibyte" | "gibibytes" => Some(Unit::GiB),
            "tib" | "tebibyte" | "tebibytes" => Some(Unit::TiB),
            _ => None,
        }
    }
}

impl fmt::Display for Unit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Size {
    bytes: u128,
}

impl Size {
    pub fn from_bytes(bytes: u128) -> Size {
        Size { bytes }
    }

    pub fn bytes(self) -> u128 {
        self.bytes
    }

    pub fn in_unit(self, unit: Unit) -> f64 {
        self.bytes as f64 / unit.multiplier() as f64
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    Empty,
    MissingUnit,
    InvalidNumber,
    UnknownUnit(String),
    Overflow,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Empty => f.write_str("size is empty"),
            ParseError::MissingUnit => f.write_str("size is missing a unit"),
            ParseError::InvalidNumber => f.write_str("size has an invalid number"),
            ParseError::UnknownUnit(unit) => write!(f, "unknown unit: {unit}"),
            ParseError::Overflow => f.write_str("size does not fit in u128 bytes"),
        }
    }
}

impl std::error::Error for ParseError {}

pub fn parse_size(input: &str) -> Result<Size, ParseError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(ParseError::Empty);
    }
    let split = trimmed
        .find(|c: char| c.is_ascii_alphabetic())
        .ok_or(ParseError::MissingUnit)?;
    let (number_part, unit_part) = trimmed.split_at(split);
    let number_part = number_part.trim();
    let unit_part = unit_part.trim();
    if number_part.is_empty() {
        return Err(ParseError::InvalidNumber);
    }
    let value = number_part
        .parse::<u128>()
        .map_err(|_| ParseError::InvalidNumber)?;
    let unit = Unit::from_label(unit_part)
        .ok_or_else(|| ParseError::UnknownUnit(unit_part.to_string()))?;
    let bytes = value
        .checked_mul(unit.multiplier())
        .ok_or(ParseError::Overflow)?;
    Ok(Size::from_bytes(bytes))
}

pub fn format_size(size: Size, unit: Unit) -> String {
    let multiplier = unit.multiplier();
    if size.bytes % multiplier == 0 {
        format!("{} {}", size.bytes / multiplier, unit.label())
    } else {
        let value = size.bytes as f64 / multiplier as f64;
        let mut text = format!("{value:.3}");
        while text.ends_with('0') {
            text.pop();
        }
        if text.ends_with('.') {
            text.pop();
        }
        format!("{text} {}", unit.label())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_binary_units() {
        let size = parse_size("10MiB").expect("valid size");
        assert_eq!(size.bytes(), 10 * 1_048_576);
    }

    #[test]
    fn parses_decimal_units_case_insensitively() {
        let size = parse_size("2 gb").expect("valid size");
        assert_eq!(size.bytes(), 2_000_000_000);
    }

    #[test]
    fn rejects_unknown_units() {
        let error = parse_size("10 parsecs").expect_err("unknown unit");
        assert_eq!(error, ParseError::UnknownUnit("parsecs".to_string()));
    }

    #[test]
    fn rejects_overflow() {
        let error = parse_size("340282366920938463463374607431768211455TiB")
            .expect_err("overflow");
        assert_eq!(error, ParseError::Overflow);
    }

    #[test]
    fn formats_exact_and_fractional_values() {
        assert_eq!(format_size(Size::from_bytes(1_048_576), Unit::MiB), "1 MiB");
        assert_eq!(format_size(Size::from_bytes(1_500), Unit::KiB), "1.465 KiB");
    }
}
