//
// Project : Fir (西湖)
// File    : src/complex/functions.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : elementary functions and derived traits of Complex:
//           conjugate, modulus, argument, exponential, square root,
//           summation, Display and Debug
//

use std::fmt::{Debug, Display, Formatter, Result};
use std::iter::Sum;

use crate::complex::Complex;

impl Complex {
    /// Squared modulus `re*re + im*im`.
    #[inline]
    pub fn abs_sqr(self) -> f64 {
        self.re * self.re + self.im * self.im
    }

    /// Modulus `|z|`, overflow-safe scaled form.
    #[inline]
    pub fn abs(self) -> f64 {
        let (a, b) = (self.re.abs(), self.im.abs());
        if a == 0.0 && b == 0.0 {
            0.0
        } else if a >= b {
            let r = b / a;
            a * (1.0 + r * r).sqrt()
        } else {
            let r = a / b;
            b * (1.0 + r * r).sqrt()
        }
    }

    /// Argument `atan2(im, re)`.
    #[inline]
    pub fn arg(self) -> f64 {
        self.im.atan2(self.re)
    }

    /// Complex conjugate.
    #[inline]
    pub const fn conj(self) -> Complex {
        Complex {
            re: self.re,
            im: -self.im,
        }
    }

    /// Complex exponential `exp(x + iy) = e^x (cos y + i sin y)`.
    #[inline]
    pub fn exp(self) -> Complex {
        let m = self.re.exp();
        Complex::new(m * self.im.cos(), m * self.im.sin())
    }

    /// `exp(self) - 1`, without the loss of the subtraction near the origin.
    #[inline]
    pub fn exp_m1(self) -> Complex {
        let (sin, cos) = (0.5 * self.im).sin_cos();
        // `exp(re) cos(im) - 1` is `(exp(re) - 1) cos(im) - (1 - cos(im))`,
        // with `cos(im)` and `1 - cos(im)` free of their cancellation
        Complex::new(
            self.re.exp_m1() * (2.0 * cos * cos - 1.0) - 2.0 * sin * sin,
            self.re.exp() * self.im.sin(),
        )
    }

    /// `(exp(self) - 1) / self`, `1` at the origin.
    #[inline]
    pub fn exprel(self) -> Complex {
        if self == Complex::ZERO {
            Complex::ONE
        } else {
            self.exp_m1() / self
        }
    }

    /// Principal square root: the root with a non-negative real part (`+0.0`,
    /// never `-0.0`). The sign of the imaginary part follows `self.im`, a
    /// signed zero included; the root of zero keeps the sign of the imaginary
    /// part. NaN in gives NaN out.
    ///
    /// It relies on the overflow-safe `abs`; the halved sums
    /// `r / 2.0 + re / 2.0` and `r / 2.0 - re / 2.0` avoid the overflow of
    /// `r + re` (halving is exact for normal values).
    ///
    /// Limits: the argument must have `max(|re|, |im|)` roughly
    /// between `f64::MIN_POSITIVE` and `f64::MAX / 2.0`. A subnormal modulus
    /// (where `r / 2.0` rounds to zero) or a modulus beyond `f64::MAX` (where
    /// `abs()` itself overflows, for example for both components `f64::MAX`)
    /// yields a zero or an infinite component. No power-of-two rescaling is
    /// done on purpose.
    #[inline]
    pub fn sqrt(self) -> Complex {
        let r = self.abs();
        if r == 0.0 {
            return Complex::new(0.0, self.im);
        }
        if self.re >= 0.0 {
            let re = (r / 2.0 + self.re / 2.0).sqrt();
            Complex::new(re, self.im / (2.0 * re))
        } else {
            let im = (r / 2.0 - self.re / 2.0).sqrt();
            Complex::new(self.im.abs() / (2.0 * im), im.copysign(self.im))
        }
    }

    /// Whether both components are finite.
    #[inline]
    pub fn is_finite(self) -> bool {
        self.re.is_finite() && self.im.is_finite()
    }
}

impl Debug for Complex {
    /// Write `Complex(re, im)`.
    ///
    /// `f` is the formatter.
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "Complex({}, {})", self.re, self.im)
    }
}

impl Display for Complex {
    /// Write `re`, the sign of the imaginary part, `|im|` and `i`, as in
    /// `2+3i` or `2-3i`; a negative zero imaginary part prints `2-0i`.
    ///
    /// `f` is the formatter.
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let sign = if self.im < 0.0 || (self.im == 0.0 && self.im.is_sign_negative()) {
            "-"
        } else {
            "+"
        };
        write!(f, "{}{}{}i", self.re, sign, self.im.abs())
    }
}

impl Sum for Complex {
    /// Fold the iterator over `+`, starting from zero.
    ///
    /// `iter` is the iterator.
    fn sum<I: Iterator<Item = Complex>>(iter: I) -> Complex {
        iter.fold(Complex::ZERO, |a, b| a + b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::f64::consts::PI;

    /// The literal table of the square-root tests: the four quadrants and
    /// the four half-axes, at the magnitudes 1e-300, 1 and 1e300.
    fn sqrt_table() -> Vec<Complex> {
        vec![
            Complex::new(3e-300, 4e-300),
            Complex::new(-4e-300, 3e-300),
            Complex::new(-3e-300, -4e-300),
            Complex::new(4e-300, -3e-300),
            Complex::new(1e-300, 0.0),
            Complex::new(-1e-300, 0.0),
            Complex::new(0.0, 1e-300),
            Complex::new(0.0, -1e-300),
            Complex::new(3.0, 4.0),
            Complex::new(-4.0, 3.0),
            Complex::new(-3.0, -4.0),
            Complex::new(4.0, -3.0),
            Complex::new(1.0, 0.0),
            Complex::new(-1.0, 0.0),
            Complex::new(0.0, 1.0),
            Complex::new(0.0, -1.0),
            Complex::new(3e300, 4e300),
            Complex::new(-4e300, 3e300),
            Complex::new(-3e300, -4e300),
            Complex::new(4e300, -3e300),
            Complex::new(1e300, 0.0),
            Complex::new(-1e300, 0.0),
            Complex::new(0.0, 1e300),
            Complex::new(0.0, -1e300),
        ]
    }

    /// Reference square root in the canceling textbook form
    /// `sqrt((r + re) / 2) + i sign(im) sqrt((r - re) / 2)` with `r = |z|`, the
    /// comparison target of the tests below.
    fn csqrt_reference(z: Complex) -> Complex {
        let r = z.abs();
        let re = ((r + z.re) / 2.0).max(0.0).sqrt();
        let mut im = ((r - z.re) / 2.0).max(0.0).sqrt();
        if z.im < 0.0 {
            im = -im;
        }
        Complex::new(re, im)
    }

    /// Modulus and squared modulus, including components of size 1e300.
    #[test]
    fn abs_and_abs_sqr_agree_and_stay_finite_for_1e300() {
        let a = Complex::new(3.0, 4.0);
        assert_eq!(a.abs_sqr(), 25.0);
        assert_eq!(a.abs(), 5.0);
        // overflow safety: huge components
        let h = Complex::new(1e300, 1e300);
        assert!((h.abs() - 1.4142135623730951e300).abs() < 1e287);
    }

    /// The `Display` form `re +/- im i` and the `Debug` form.
    #[test]
    fn display_writes_re_and_im_and_debug_the_struct() {
        assert_eq!(Complex::from(2.0).to_string(), "2+0i");
        assert_eq!(Complex::from((1.0, -1.0)).to_string(), "1-1i");
        assert_eq!(
            format!("{:?}", Complex::new(0.5, 0.25)),
            "Complex(0.5, 0.25)"
        );
    }

    /// Squaring the root gives the argument back, on the four quadrants and
    /// the four half-axes at the magnitudes 1e-300, 1 and 1e300.
    #[test]
    fn sqrt_squares_back() {
        for z in sqrt_table() {
            assert!(
                (z.sqrt() * z.sqrt() - z).abs() <= 1e-13 * z.abs(),
                "sqrt({z}) does not square back"
            );
        }
    }

    /// The root has a non-negative real part and its imaginary part follows
    /// the sign of the argument's; the literal cases hold exactly, and the
    /// two components of the root of `i` differ by one ulp.
    #[test]
    fn sqrt_is_principal() {
        for z in sqrt_table() {
            let s = z.sqrt();
            assert!(
                s.re >= 0.0 && !s.re.is_sign_negative(),
                "real part of sqrt({z})"
            );
            assert!(
                s.im.is_sign_negative() == z.im.is_sign_negative(),
                "imaginary sign of sqrt({z})"
            );
        }
        assert_eq!(Complex::ZERO.sqrt(), Complex::ZERO);
        assert_eq!(Complex::ONE.sqrt(), Complex::ONE);
        assert_eq!(Complex::new(-1.0, 0.0).sqrt(), Complex::I);
        assert_eq!(Complex::new(-4.0, 0.0).sqrt(), Complex::new(0.0, 2.0));
        assert_eq!(Complex::new(-4.0, -0.0).sqrt(), Complex::new(0.0, -2.0));
        let s = Complex::I.sqrt();
        let half = 0.5f64.sqrt();
        assert!((s.re - half).abs() <= 1e-15, "real part of sqrt(i)");
        assert!((s.im - half).abs() <= 1e-15, "imaginary part of sqrt(i)");
        assert_eq!(s.re.to_bits().abs_diff(s.im.to_bits()), 1, "one ulp");
    }

    /// For a negative real part and a tiny imaginary part the root keeps its
    /// small real part, which the canceling form of the reference loses.
    #[test]
    fn sqrt_beats_the_naive_form() {
        let z = Complex::new(-1.0, 1e-12);
        assert!((z.sqrt() - Complex::new(5e-13, 1.0)).abs() < 1e-14);
        assert_eq!(csqrt_reference(z).re, 0.0);
    }

    /// The root stays finite and principal for arguments of magnitude 1e308
    /// and 1e-300.
    #[test]
    fn sqrt_stays_finite_for_huge_and_tiny_arguments() {
        for (re, im) in [
            (1.5e308, 1e300),
            (-1.5e308, -1e300),
            (1e-300, 1e-300),
            (-1e-300, 1e-300),
        ] {
            let z = Complex::new(re, im);
            let s = z.sqrt();
            assert!(s.is_finite(), "sqrt({z}) is not finite");
            assert!(s.re >= 0.0, "sqrt({z}) has a negative real part");
            assert!(
                (s * s - z).abs() <= 1e-13 * z.abs(),
                "sqrt({z}) does not square back"
            );
        }
    }

    /// A signed zero imaginary part survives the root, and the root of zero
    /// is an unsigned zero.
    #[test]
    fn sqrt_keeps_the_sign_of_a_zero_imaginary_part() {
        let s = Complex::new(0.0, -0.0).sqrt();
        assert!(!s.re.is_sign_negative() && s.im.is_sign_negative());
        let s = Complex::ZERO.sqrt();
        assert!(!s.re.is_sign_negative() && !s.im.is_sign_negative());
    }

    /// Conjugation commutes with `exp`; modulus and argument of `exp(z)`;
    /// Euler's identity `exp(i pi) = -1`.
    #[test]
    fn exp_commutes_with_conj_and_has_the_modulus_exp_re() {
        let z = Complex::new(0.3, 0.7);
        assert!((z.exp().conj() - z.conj().exp()).abs() < 1e-15, "conj exp");
        // |exp(z)| = exp(x) and arg(exp(z)) = y, for growing and decaying z
        for z in [Complex::new(0.3, 0.7), Complex::new(-2.0, 1.1)] {
            let e = z.exp();
            assert!((e.abs() - z.re.exp()).abs() < 1e-15, "exp modulus of {z}");
            assert!((e.arg() - z.im).abs() < 1e-15, "exp argument of {z}");
        }
        // exp(i pi) = -1
        let euler = (Complex::I * PI).exp() + Complex::ONE;
        assert!(euler.abs() < 1e-15, "exp(i pi) + 1 = {euler}");
    }

    /// Near the origin `exp_m1` is the argument itself to second order, and
    /// `exprel` multiplied by the argument gives `exp_m1` back to round-off;
    /// the origin is handled.
    #[test]
    fn exp_m1_and_exprel_agree_near_zero() {
        let z = Complex::new(1e-10, 1e-10);
        assert!((z.exp_m1() - z).abs() < 1e-19);
        let a = z.exprel() * z;
        let b = z.exp_m1();
        assert!((a.re - b.re).abs() <= f64::EPSILON * b.abs(), "real part");
        assert!(
            (a.im - b.im).abs() <= f64::EPSILON * b.abs(),
            "imaginary part"
        );
        assert_eq!(Complex::ZERO.exprel(), Complex::ONE);
        assert_eq!(Complex::ZERO.exp_m1(), Complex::ZERO);
    }

    /// On a 16 x 10 grid of arguments `exp_m1` agrees with `exp - 1` to the
    /// relative accuracy of the latter.
    #[test]
    fn exp_m1_matches_exp_minus_one() {
        let real = [
            -5.0, -3.0, -2.0, -1.5, -1.0, -0.5, -0.2, -0.1, 0.1, 0.2, 0.5, 1.0, 1.5, 2.0, 3.0, 5.0,
        ];
        let imag = [-3.0, -1.0, -0.3, -0.1, 0.1, 0.3, 1.0, 3.0, 6.0, 9.0];
        let mut count = 0;
        for re in real {
            for im in imag {
                let z = Complex::new(re, im);
                assert!(
                    (z.exp_m1() - (z.exp() - Complex::ONE)).abs() <= 1e-12 * z.exp_m1().abs(),
                    "exp_m1({z})"
                );
                count += 1;
            }
        }
        assert_eq!(count, 160);
    }

    /// Finite components give true; a NaN or an infinity in either part
    /// gives false.
    #[test]
    fn is_finite_cases() {
        assert!(Complex::new(1.0, -2.5).is_finite());
        assert!(!Complex::new(f64::NAN, 0.0).is_finite());
        assert!(!Complex::new(0.0, f64::NAN).is_finite());
        assert!(!Complex::new(f64::INFINITY, 0.0).is_finite());
        assert!(!Complex::new(0.0, f64::NEG_INFINITY).is_finite());
    }
}
