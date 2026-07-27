//! Number formatting for display.
//!
//! Hand-rolled rather than pulling in a formatting crate — the dependency set is
//! deliberately small, and the rules here are fixed (two decimals, comma groups).

/// Format an amount with thousands separators and exactly two decimals.
pub fn format_amount(value: f64) -> String {
    let negative = value < 0.0;
    let formatted = format!("{:.2}", value.abs());

    let (int_part, frac_part) = formatted
        .split_once('.')
        .expect("{:.2} always emits a decimal point");

    let mut grouped = String::with_capacity(int_part.len() + int_part.len() / 3);
    for (idx, ch) in int_part.chars().enumerate() {
        // Separator every 3 digits, counting back from the decimal point, so the
        // leading group may be 1-3 digits long.
        if idx > 0 && (int_part.len() - idx) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(ch);
    }

    if negative {
        format!("-{grouped}.{frac_part}")
    } else {
        format!("{grouped}.{frac_part}")
    }
}

/// Signed variant for net-balance figures: renders a leading `+` on non-negative
/// values so the direction is always explicit rather than inferred from color.
pub fn format_signed(value: f64) -> String {
    if value >= 0.0 {
        format!("+{}", format_amount(value))
    } else {
        format_amount(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_thousands_and_pads_decimals() {
        assert_eq!(format_amount(0.0), "0.00");
        assert_eq!(format_amount(999.5), "999.50");
        assert_eq!(format_amount(1234.5), "1,234.50");
        assert_eq!(format_amount(1234567.891), "1,234,567.89");
        assert_eq!(format_amount(-4200.0), "-4,200.00");
    }

    #[test]
    fn signed_always_shows_direction() {
        assert_eq!(format_signed(750.0), "+750.00");
        assert_eq!(format_signed(0.0), "+0.00");
        assert_eq!(format_signed(-750.0), "-750.00");
    }
}
