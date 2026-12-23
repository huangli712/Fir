//
// Project : Fir (西湖)
// File    : src/format/scientific.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : C-style scientific notation
//

/// C-style `%.{digits}e` of `x`: scientific notation.
///
/// The mantissa carries `digits` fractional digits and the exponent is
/// signed with at least two digits (`4.16666666666666685e-01` for 17
/// digits). NaN and the infinities are written as C printf does (`nan`,
/// `inf` and `-inf`).
///
/// `x` is the number to format and `digits` the number of fractional
/// digits.
///
/// # Panics
///
/// Panics when `digits` is not in `1..=17`.
pub fn fmt_e(x: f64, digits: usize) -> String {
    assert!(
        (1..=17).contains(&digits),
        "fmt_e: digits must be in 1..=17"
    );
    if !x.is_finite() {
        // C printf style; Rust's f64 parser accepts these tokens back
        if x.is_nan() {
            return "nan".to_string();
        }
        return if x < 0.0 {
            "-inf".to_string()
        } else {
            "inf".to_string()
        };
    }
    let s = format!("{x:.digits$e}");
    let (mant, exp) = s.split_once('e').expect("{:e} always contains 'e'");
    let e: i32 = exp.parse().expect("{:e} exponent is an integer");
    let esign = if e < 0 { '-' } else { '+' };
    format!("{mant}e{esign}{:02}", e.abs())
}

/// C-style `%.17e` of `x`: scientific notation with 17 fractional digits.
///
/// `x` is the number to format.
pub fn fmt_e17(x: f64) -> String {
    fmt_e(x, 17)
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::f64::consts::PI;

    use crate::rng::{Rng, SplitMix64};

    /// Sample values with their C `%.17g` and `%.6g` spellings.
    const TABLE: [(f64, &str, &str); 26] = [
        (0.0, "0", "0"),
        (-0.0, "0", "0"),
        (1.0, "1", "1"),
        (-1.0, "-1", "-1"),
        (0.1, "0.10000000000000001", "0.1"),
        (1e-5, "1.0000000000000001e-05", "1e-05"),
        (1e-4, "0.0001", "0.0001"),
        (9.9999e-5, "9.9999000000000003e-05", "9.9999e-05"),
        (999999.6, "999999.59999999998", "1e+06"),
        (1e5, "100000", "100000"),
        (250000.0, "250000", "250000"),
        (100000.0, "100000", "100000"),
        (123456.0, "123456", "123456"),
        (9999999.0, "9999999", "1e+07"),
        (1e16, "10000000000000000", "1e+16"),
        (9.99e16, "99900000000000000", "9.99e+16"),
        (1e17, "1e+17", "1e+17"),
        (1e100, "1e+100", "1e+100"),
        (f64::MAX, "1.7976931348623157e+308", "1.79769e+308"),
        (f64::MIN_POSITIVE, "2.2250738585072014e-308", "2.22507e-308"),
        (1e-320, "9.9998886718268301e-321", "9.99989e-321"),
        (f64::INFINITY, "inf", "inf"),
        (f64::NEG_INFINITY, "-inf", "-inf"),
        (f64::NAN, "nan", "nan"),
        (0.41666666666666685, "0.41666666666666685", "0.416667"),
        // pi cut to 15 significant digits (the literal itself would trip
        // clippy::approx_constant)
        ((PI * 1e14).trunc() / 1e14, "3.14159265358979", "3.14159"),
    ];

    /// Reference `%.17e` formatter written out for the fixed 17 digits, the
    /// comparison target of the 17-digit tests.
    fn fmt_e17_reference(x: f64) -> String {
        if !x.is_finite() {
            // C printf style; Rust's f64 parser accepts these tokens back
            if x.is_nan() {
                return "nan".to_string();
            }
            return if x < 0.0 {
                "-inf".to_string()
            } else {
                "inf".to_string()
            };
        }
        let s = format!("{:.17e}", x);
        let (mant, exp) = s.split_once('e').expect("{:e} always contains 'e'");
        let e: i32 = exp.parse().expect("{:e} exponent is an integer");
        let esign = if e < 0 { '-' } else { '+' };
        format!("{mant}e{esign}{:02}", e.abs())
    }

    /// `fmt_e17`: 17 decimals and the printf exponent.
    #[test]
    fn fmt_e17_printf_scientific() {
        // values and their C printf("%.17e") outputs
        assert_eq!(fmt_e17(0.0), "0.00000000000000000e+00");
        assert_eq!(fmt_e17(-0.0), "-0.00000000000000000e+00");
        assert_eq!(fmt_e17(0.5), "5.00000000000000000e-01");
        assert_eq!(fmt_e17(4.166_666_666_666_667e-1), "4.16666666666666685e-01");
        assert_eq!(fmt_e17(1.0e-7), "9.99999999999999955e-08");
        assert_eq!(fmt_e17(1.0e100), "1.00000000000000002e+100");
        assert_eq!(fmt_e17(5.0e-324), "4.94065645841246544e-324");
        // non-finite values as C printf writes them
        assert_eq!(fmt_e17(f64::NAN), "nan");
        assert_eq!(fmt_e17(f64::INFINITY), "inf");
        assert_eq!(fmt_e17(f64::NEG_INFINITY), "-inf");
        // every finite value survives a text round trip
        for x in [0.1f64, -6.02e23, 5.0e-324, 1.7976931348623157e308] {
            let back: f64 = fmt_e17(x).parse().unwrap();
            assert_eq!(back, x);
        }
    }

    /// `fmt_e17` is `fmt_e` at 17 digits.
    #[test]
    fn fmt_e17_calls_fmt_e() {
        for (x, _, _) in TABLE {
            assert_eq!(fmt_e17(x), fmt_e(x, 17), "x = {x}");
        }
    }

    /// `fmt_e` against C `%.{digits}e`.
    #[test]
    fn fmt_e_table() {
        assert_eq!(fmt_e(1.0, 17), "1.00000000000000000e+00");
        assert_eq!(fmt_e(0.1, 17), "1.00000000000000006e-01");
        assert_eq!(fmt_e(1e5, 6), "1.000000e+05");
        assert_eq!(fmt_e(-2.5e-3, 3), "-2.500e-03");
        assert_eq!(fmt_e(1e100, 2), "1.00e+100");
        assert_eq!(fmt_e(2.5, 1), "2.5e+00");
        assert_eq!(fmt_e(f64::NAN, 17), "nan");
        assert_eq!(fmt_e(f64::NEG_INFINITY, 17), "-inf");
    }

    /// `fmt_e` at 17 digits equals the 17-digit reference on the table
    /// and on 20000 random finite values.
    #[test]
    fn fmt_e_matches_the_17_digit_reference() {
        for (x, _, _) in TABLE {
            assert_eq!(fmt_e(x, 17), fmt_e17_reference(x), "fmt_e({x}, 17)");
        }
        let mut rng = SplitMix64::new(0x9e3779b97f4a7c15);
        let mut checked = 0;
        while checked < 20000 {
            let x = f64::from_bits(rng.next_u64());
            if !x.is_finite() {
                continue;
            }
            assert_eq!(fmt_e(x, 17), fmt_e17_reference(x), "fmt_e({x}, 17)");
            checked += 1;
        }
    }

    /// Eighteen digits are rejected by `fmt_e`.
    #[test]
    #[should_panic(expected = "fmt_e: digits must be in 1..=17")]
    fn fmt_e_with_eighteen_digits_panics() {
        fmt_e(1.0, 18);
    }
}
