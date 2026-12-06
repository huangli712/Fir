//
// Project : Fir (西湖)
// File    : src/format.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : C-style number formatting
//

//!
//! C-style `%e` and `%g` number formatting.
//!

/// C-style `%.{digits}e`: scientific notation with `digits` fractional
/// digits and a signed exponent of at least two digits
/// (`4.16666666666666685e-01` for 17 digits); NaN and the infinities are
/// written as C printf does (`nan`, `inf`, `-inf`).
///
/// `x` is the number to format and `digits` the number of fractional
/// digits.
///
/// # Panics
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

/// C `%.{digits}g` formatting of a float: `digits` significant digits,
/// fixed notation for exponents in `-4..digits`, scientific notation
/// otherwise (C `%g` semantics); NaN and the infinities are written as C
/// printf does. The decimal exponent is taken from the `%.{digits - 1}e`
/// form, so a value just below a power of ten is not rounded onto the
/// power by `log10`. Trailing zeros are stripped from the fractional part
/// only, and `-0` is written as `0`.
///
/// `x` is the number to format and `digits` the number of significant
/// digits.
///
/// # Panics
/// Panics when `digits` is not in `1..=17`.
pub fn fmt_g(x: f64, digits: usize) -> String {
    assert!(
        (1..=17).contains(&digits),
        "fmt_g: digits must be in 1..=17"
    );
    if x == 0.0 {
        return "0".to_string();
    }
    if x.is_nan() {
        return "nan".to_string();
    }
    if x.is_infinite() {
        return if x > 0.0 { "inf" } else { "-inf" }.to_string();
    }
    let last = digits - 1;
    // the decimal exponent from the %.{last}e form
    let e = format!("{x:.last$e}");
    let exp: i32 = e
        .split('e')
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    if !(-4..digits as i32).contains(&exp) {
        // %e style, trailing zeros of the mantissa stripped
        let mut mantissa = e.clone();
        let epos = mantissa.find('e').unwrap();
        let suffix = mantissa.split_off(epos);
        if mantissa.contains('.') {
            while mantissa.ends_with('0') {
                mantissa.pop();
            }
            if mantissa.ends_with('.') {
                mantissa.pop();
            }
        }
        // C prints at least two exponent digits
        let (_, digits) = suffix.split_once('e').unwrap();
        let (sign, mag) = if let Some(m) = digits.strip_prefix('-') {
            ('-', m)
        } else {
            ('+', digits.strip_prefix('+').unwrap_or(digits))
        };
        if mag.len() < 2 {
            format!("{mantissa}e{sign}0{mag}")
        } else {
            format!("{mantissa}e{sign}{mag}")
        }
    } else {
        // %f style with last - exp decimals, trailing zeros stripped
        let prec = (last as i32 - exp).max(0) as usize;
        let mut s = format!("{x:.prec$}");
        if s.contains('.') {
            while s.ends_with('0') {
                s.pop();
            }
            if s.ends_with('.') {
                s.pop();
            }
        }
        s
    }
}

/// C-style `%.17e` of `x`, the spelling of the values in the reference
/// files.
///
/// `x` is the number to format.
pub fn fmt_e17(x: f64) -> String {
    fmt_e(x, 17)
}

/// C `%.17g` of `x`: the shortest representation with 17 significant
/// digits.
///
/// `x` is the number to format.
pub fn fmt_g17(x: f64) -> String {
    fmt_g(x, 17)
}

/// C `%.6g` of `x`: 6 significant digits, the default formatting of a
/// `double` by C++ `std::ostream`.
///
/// `x` is the number to format.
///
/// The output follows C printf, so it differs from the `fmt_g6` of nQIST
/// for the values of `[1e5, 1e6)` whose fixed form has no decimals and ends
/// with a zero (`100000` against `1`).
pub fn fmt_g6(x: f64) -> String {
    fmt_g(x, 6)
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::f64::consts::PI;

    use crate::rng::{Rng, SplitMix64};

    /// The values of the task with their C `%.17g` and `%.6g` spellings.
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

    /// KadanoffBaym `src/io/format.rs:32-49`: `fmt_e17`, verbatim.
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

    /// KadanoffBaym `src/io/format.rs:59-115`: `fmt_g17`, verbatim.
    fn fmt_g17_reference(x: f64) -> String {
        if x == 0.0 {
            return "0".to_string();
        }
        if x.is_nan() {
            return "nan".to_string();
        }
        if x.is_infinite() {
            return if x > 0.0 { "inf" } else { "-inf" }.to_string();
        }
        // the decimal exponent from the %.16e form
        let e = format!("{x:.16e}");
        let exp: i32 = e
            .split('e')
            .nth(1)
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);
        if !(-4..17).contains(&exp) {
            // %e style, trailing zeros of the mantissa stripped
            let mut mantissa = e.clone();
            let epos = mantissa.find('e').unwrap();
            let suffix = mantissa.split_off(epos);
            if mantissa.contains('.') {
                while mantissa.ends_with('0') {
                    mantissa.pop();
                }
                if mantissa.ends_with('.') {
                    mantissa.pop();
                }
            }
            // C prints at least two exponent digits
            let (_, digits) = suffix.split_once('e').unwrap();
            let (sign, mag) = if let Some(m) = digits.strip_prefix('-') {
                ('-', m)
            } else {
                ('+', digits.strip_prefix('+').unwrap_or(digits))
            };
            if mag.len() < 2 {
                format!("{mantissa}e{sign}0{mag}")
            } else {
                format!("{mantissa}e{sign}{mag}")
            }
        } else {
            // %f style with 16 - exp decimals, trailing zeros stripped
            let prec = (16 - exp).max(0) as usize;
            let mut s = format!("{x:.prec$}");
            if s.contains('.') {
                while s.ends_with('0') {
                    s.pop();
                }
                if s.ends_with('.') {
                    s.pop();
                }
            }
            s
        }
    }

    /// nQIST `src/io.rs:468-492`: `fmt_g6`, verbatim.
    fn fmt_g6_reference(x: f64) -> String {
        if x == 0.0 {
            return "0".to_string();
        }
        if x.is_nan() {
            return "nan".to_string();
        }
        if !x.is_finite() {
            return if x < 0.0 { "-inf" } else { "inf" }.to_string();
        }
        // round to 6 significant digits first: the rounded exponent
        // decides the branch (e.g. 999999.6 -> "1e+06", like printf %g)
        let raw = format!("{x:.5e}");
        let (mant, e) = raw.split_once('e').expect("scientific format");
        let ev: i32 = e.parse().expect("exponent");
        if (-4..6).contains(&ev) {
            let prec = (5 - ev) as usize;
            let s = format!("{x:.prec$}");
            s.trim_end_matches('0').trim_end_matches('.').to_string()
        } else {
            let mant = mant.trim_end_matches('0').trim_end_matches('.');
            let (sign, ea) = if ev < 0 { ('-', -ev) } else { ('+', ev) };
            format!("{mant}e{sign}{ea:02}")
        }
    }

    /// KadanoffBaym `fmt_e17_printf_scientific`: 17 decimals and the printf
    /// exponent.
    #[test]
    fn fmt_e17_printf_scientific() {
        // values and their C printf("%.17e") outputs (gcc probe)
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

    /// KadanoffBaym `fmt_g17_notational_boundaries`: the specials and the
    /// switch to the scientific notation.
    #[test]
    fn fmt_g17_notational_boundaries() {
        // zero and non-finite specials, written as C printf does
        assert_eq!(fmt_g17(0.0), "0");
        assert_eq!(fmt_g17(f64::NAN), "nan");
        assert_eq!(fmt_g17(f64::INFINITY), "inf");
        // fixed branch: trailing zeros trimmed
        assert_eq!(fmt_g17(1.0), "1");
        assert_eq!(fmt_g17(-2.5), "-2.5");
        assert_eq!(fmt_g17(1.0 / 3.0), "0.33333333333333331");
        // exp = 16 stays fixed, exp = 17 switches to scientific;
        // integer zeros survive (C probe verified)
        assert_eq!(fmt_g17(1e16), "10000000000000000");
        assert_eq!(fmt_g17(1.5e16), "15000000000000000");
        assert_eq!(fmt_g17(9999999999999998.0), "9999999999999998");
        assert_eq!(fmt_g17(1234567890123456.0), "1234567890123456");
        assert_eq!(fmt_g17(1e17), "1e+17");
        // scientific branch keeps the 17th significant digit
        assert_eq!(fmt_g17(2e-5), "2.0000000000000002e-05");
        // exp = -5 switches to scientific with a 2-digit exponent
        assert_eq!(fmt_g17(1e-5), "1.0000000000000001e-05");
        // exp = -4 stays fixed (trailing zeros trimmed)
        assert_eq!(fmt_g17(1e-4), "0.0001");
        assert_eq!(fmt_g17(1.2345678901234567e-4), "0.00012345678901234567");
        // a value just below a power of ten keeps the exponent of the
        // power minus one (C probe verified)
        assert_eq!(fmt_g17(9.999999999999999e-5), "9.9999999999999991e-05");
        assert_eq!(fmt_g17(9.999999999999998e16), "99999999999999984");
    }

    /// nQIST `fmt_g6_matches_cpp_cout`: samples of the C++ `std::ostream`
    /// default formatting.
    #[test]
    fn fmt_g6_matches_cpp_cout() {
        // samples taken from the PPSC run.log references
        assert_eq!(fmt_g6(16.8995), "16.8995");
        assert_eq!(fmt_g6(10.0125), "10.0125");
        assert_eq!(fmt_g6(2.00111), "2.00111");
        assert_eq!(fmt_g6(-1.63874), "-1.63874");
        assert_eq!(fmt_g6(1e-8), "1e-08");
        assert_eq!(fmt_g6(1e-5), "1e-05");
        // branch boundaries and rounding
        assert_eq!(fmt_g6(0.0), "0");
        assert_eq!(fmt_g6(0.0001), "0.0001");
        assert_eq!(fmt_g6(0.02), "0.02");
        assert_eq!(fmt_g6(6.04), "6.04");
        assert_eq!(fmt_g6(123456.7), "123457");
        assert_eq!(fmt_g6(999999.6), "1e+06");
        assert_eq!(fmt_g6(1000000.0), "1e+06");
        assert_eq!(fmt_g6(0.9999996), "1");
        assert_eq!(fmt_g6(-1234567.0), "-1.23457e+06");
        assert_eq!(fmt_g6(f64::NAN), "nan");
        assert_eq!(fmt_g6(f64::INFINITY), "inf");
        assert_eq!(fmt_g6(f64::NEG_INFINITY), "-inf");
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

    /// The general forms against C printf: `%.17g` and `%.6g`.
    #[test]
    fn format_table() {
        for (x, g17, g6) in TABLE {
            assert_eq!(fmt_g(x, 17), g17, "fmt_g({x}, 17)");
            assert_eq!(fmt_g(x, 6), g6, "fmt_g({x}, 6)");
        }
    }

    /// The three wrappers are the general forms at fixed digits.
    #[test]
    fn wrappers_call_the_general_form() {
        for (x, _, _) in TABLE {
            assert_eq!(fmt_e17(x), fmt_e(x, 17), "x = {x}");
            assert_eq!(fmt_g17(x), fmt_g(x, 17), "x = {x}");
            assert_eq!(fmt_g6(x), fmt_g(x, 6), "x = {x}");
        }
    }

    /// Bit-exact with the two KadanoffBaym functions, on the table and on
    /// 20000 random finite values.
    #[test]
    fn matches_the_17_digit_reference() {
        for (x, _, _) in TABLE {
            assert_eq!(fmt_e(x, 17), fmt_e17_reference(x), "fmt_e({x}, 17)");
            assert_eq!(fmt_g(x, 17), fmt_g17_reference(x), "fmt_g({x}, 17)");
        }
        let mut rng = SplitMix64::new(0x9e3779b97f4a7c15);
        let mut checked = 0;
        while checked < 20000 {
            let x = f64::from_bits(rng.next_u64());
            if !x.is_finite() {
                continue;
            }
            assert_eq!(fmt_e(x, 17), fmt_e17_reference(x), "fmt_e({x}, 17)");
            assert_eq!(fmt_g(x, 17), fmt_g17_reference(x), "fmt_g({x}, 17)");
            checked += 1;
        }
    }

    /// Equal to the nQIST `fmt_g6` outside its defect: for a value whose
    /// `%.5e` exponent is 5 the fixed form has no decimals, and the nQIST
    /// function strips the trailing zeros of the integer part.
    #[test]
    fn matches_the_6_digit_reference_outside_the_defect() {
        for (x, _, g6) in TABLE {
            if !x.is_finite() {
                continue;
            }
            assert_eq!(fmt_g(x, 6), g6, "fmt_g({x}, 6)");
        }
        let mut rng = SplitMix64::new(0x9e3779b97f4a7c15);
        let mut checked = 0;
        while checked < 20000 {
            let x = f64::from_bits(rng.next_u64());
            if !x.is_finite() {
                continue;
            }
            let exponent_is_five = format!("{x:.5e}").split('e').nth(1) == Some("5");
            let want = if exponent_is_five {
                format!("{x:.0}")
            } else {
                fmt_g6_reference(x)
            };
            assert_eq!(fmt_g(x, 6), want, "fmt_g({x}, 6)");
            checked += 1;
        }
    }

    /// Zero digits are rejected by `fmt_g`.
    #[test]
    #[should_panic(expected = "fmt_g: digits must be in 1..=17")]
    fn digits_out_of_range_panics_fmt_g() {
        fmt_g(1.0, 0);
    }

    /// Eighteen digits are rejected by `fmt_e`.
    #[test]
    #[should_panic(expected = "fmt_e: digits must be in 1..=17")]
    fn digits_out_of_range_panics_fmt_e() {
        fmt_e(1.0, 18);
    }
}
