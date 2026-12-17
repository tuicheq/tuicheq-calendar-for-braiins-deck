//! Pure month / day label formatting for the date face.

const MONTHS_LONG: [&str; 12] = [
    "JANUARY",
    "FEBRUARY",
    "MARCH",
    "APRIL",
    "MAY",
    "JUNE",
    "JULY",
    "AUGUST",
    "SEPTEMBER",
    "OCTOBER",
    "NOVEMBER",
    "DECEMBER",
];

const MONTHS_SHORT: [&str; 12] = [
    "JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT", "NOV", "DEC",
];

/// English ordinal suffix for a calendar day (`1` → `"ST"`).
#[must_use]
pub fn ordinal_suffix(day: u8) -> &'static str {
    match day {
        11 | 12 | 13 => "TH",
        _ => match day % 10 {
            1 => "ST",
            2 => "ND",
            3 => "RD",
            _ => "TH",
        },
    }
}

/// Lowercase ordinal suffix (`1` → `"st"`).
#[must_use]
pub fn ordinal_suffix_lower(day: u8) -> &'static str {
    match day {
        11 | 12 | 13 => "th",
        _ => match day % 10 {
            1 => "st",
            2 => "nd",
            3 => "rd",
            _ => "th",
        },
    }
}

/// Uppercase short month, or `""` when `month` is not 1..=12.
#[must_use]
pub fn month_short_upper(month: u8) -> &'static str {
    month
        .checked_sub(1)
        .and_then(|i| MONTHS_SHORT.get(usize::from(i)))
        .copied()
        .unwrap_or_default()
}

/// Uppercase full month, or `""` when `month` is not 1..=12.
#[must_use]
pub fn month_long_upper(month: u8) -> &'static str {
    month
        .checked_sub(1)
        .and_then(|i| MONTHS_LONG.get(usize::from(i)))
        .copied()
        .unwrap_or_default()
}

/// Day with uppercase ordinal, e.g. `12` → `"12TH"`.
#[must_use]
pub fn day_ordinal_upper(day: u8) -> String {
    format!("{day}{}", ordinal_suffix(day))
}

/// Day with a lowercase ordinal suffix, e.g. `12` → `"12th"`.
#[must_use]
pub fn day_ordinal(day: u8) -> String {
    format!("{day}{}", ordinal_suffix_lower(day))
}

/// Compact face parts: short month, day digits, lowercase suffix.
#[must_use]
pub fn compact_parts(month: u8, day: u8) -> (String, String, &'static str) {
    (
        month_short_upper(month).to_owned(),
        format!("{day}"),
        ordinal_suffix_lower(day),
    )
}

/// Wide face copy: `DECEMBER 12TH`.
#[must_use]
pub fn wide_label(month: u8, day: u8) -> String {
    format!("{} {}", month_long_upper(month), day_ordinal_upper(day))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordinals() {
        assert_eq!(ordinal_suffix(1), "ST");
        assert_eq!(ordinal_suffix(2), "ND");
        assert_eq!(ordinal_suffix(3), "RD");
        assert_eq!(ordinal_suffix(4), "TH");
        assert_eq!(ordinal_suffix(11), "TH");
        assert_eq!(ordinal_suffix(12), "TH");
        assert_eq!(ordinal_suffix(13), "TH");
        assert_eq!(ordinal_suffix(21), "ST");
        assert_eq!(ordinal_suffix(22), "ND");
        assert_eq!(ordinal_suffix(23), "RD");
        assert_eq!(ordinal_suffix(31), "ST");
    }

    #[test]
    fn labels() {
        assert_eq!(wide_label(12, 12), "DECEMBER 12TH");
        assert_eq!(
            compact_parts(12, 12),
            ("DEC".into(), "12".into(), "th")
        );
        assert_eq!(day_ordinal(1), "1st");
        assert_eq!(day_ordinal(22), "22nd");
        assert_eq!(ordinal_suffix_lower(3), "rd");
        assert_eq!(month_long_upper(0), "");
        assert_eq!(month_short_upper(13), "");
    }
}
