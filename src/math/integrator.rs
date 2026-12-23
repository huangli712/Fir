//
// Project : Fir (西湖)
// File    : src/math/integrator.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : a buffer-reusing fourth-order Runge-Kutta step
//

use std::array::from_fn;

use crate::complex::Complex;

/// Classic fourth-order Runge-Kutta step for `y' = rhs(t, y)`, reusing its
/// buffers.
///
/// The stage derivatives and the argument of the right-hand side live in
/// private buffers, so [`RungeKutta4::step`] allocates nothing.
pub struct RungeKutta4 {
    /// The four stage derivatives.
    k: [Vec<Complex>; 4],

    /// The argument of the right-hand side.
    arg: Vec<Complex>,
}

impl RungeKutta4 {
    /// Creates the buffers for a state of length `dim`.
    ///
    /// `dim` is the length of the state vector.
    ///
    /// # Panics
    ///
    /// Panics when `dim` is zero.
    pub fn new(dim: usize) -> RungeKutta4 {
        assert!(dim > 0, "RungeKutta4::new: dim must be positive");
        RungeKutta4 {
            k: from_fn(|_| vec![Complex::ZERO; dim]),
            arg: vec![Complex::ZERO; dim],
        }
    }

    /// Performs one step of size `h` from `(t, y)` and stores the result in
    /// `y`.
    ///
    /// `t` is the time and `y` the state on entry, which holds the advanced
    /// state on return. `rhs` must overwrite every element of its third
    /// argument with the derivative at its first two arguments. `h` is the
    /// step size; it is not checked.
    ///
    /// # Panics
    ///
    /// Panics when the length of `y` differs from `dim`.
    pub fn step(
        &mut self,
        mut rhs: impl FnMut(f64, &[Complex], &mut [Complex]),
        t: f64,
        y: &mut [Complex],
        h: f64,
    ) {
        assert_eq!(
            y.len(),
            self.arg.len(),
            "RungeKutta4::step: state length mismatch"
        );
        let [k1, k2, k3, k4] = &mut self.k;
        let arg = &mut self.arg;
        rhs(t, y, k1);
        for k in 0..y.len() {
            arg[k] = y[k] + k1[k].scale(0.5 * h);
        }
        rhs(t + 0.5 * h, arg, k2);
        for k in 0..y.len() {
            arg[k] = y[k] + k2[k].scale(0.5 * h);
        }
        rhs(t + 0.5 * h, arg, k3);
        for k in 0..y.len() {
            arg[k] = y[k] + k3[k].scale(h);
        }
        rhs(t + h, arg, k4);
        for k in 0..y.len() {
            y[k] += (k1[k] + k2[k].scale(2.0) + k3[k].scale(2.0) + k4[k]).scale(h / 6.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::cell::Cell;

    /// Reference Runge-Kutta step with the stage arrays spelled out, the
    /// comparison target of `RungeKutta4::step`.
    fn step_reference(
        f: impl Fn(f64, &[Complex]) -> Vec<Complex>,
        t: f64,
        y: &mut [Complex],
        step: f64,
    ) {
        let add = |y: &[Complex], k: &[Complex], c: f64| -> Vec<Complex> {
            y.iter().zip(k).map(|(&a, &b)| a + b.scale(c)).collect()
        };
        let k1 = f(t, y);
        let k2 = f(t + 0.5 * step, &add(y, &k1, 0.5 * step));
        let k3 = f(t + 0.5 * step, &add(y, &k2, 0.5 * step));
        let k4 = f(t + step, &add(y, &k3, step));
        for a in 0..y.len() {
            y[a] += (k1[a] + k2[a].scale(2.0) + k3[a].scale(2.0) + k4[a]).scale(step / 6.0);
        }
    }

    /// A constant right-hand side is integrated exactly.
    #[test]
    fn runge_kutta4_integrates_a_constant_rhs_exactly() {
        let c = Complex::new(1.0, -2.0);
        let y0 = [
            Complex::new(0.5, 0.0),
            Complex::ZERO,
            Complex::new(-1.0, 2.0),
        ];
        let mut y = y0;
        let mut stepper = RungeKutta4::new(3);
        stepper.step(|_t, _y, dy| dy.fill(c), 0.0, &mut y, 0.1);
        for (got, start) in y.iter().zip(y0) {
            let want = start + c * 0.1;
            assert!((*got - want).abs() < 1e-15, "{got} instead of {want}");
        }
    }

    /// The error of the rotation `y' = i y` shrinks by the fourth-order
    /// factor when the step is halved.
    #[test]
    fn runge_kutta4_is_fourth_order_on_a_rotation() {
        let i = Complex::new(0.0, 1.0);
        let integrate = |h: f64| -> Complex {
            let steps = (1.0 / h) as usize;
            let mut y = [Complex::ONE];
            let mut stepper = RungeKutta4::new(1);
            for k in 0..steps {
                let t = k as f64 * h;
                stepper.step(|_t, y, dy| dy[0] = i * y[0], t, &mut y, h);
            }
            y[0]
        };
        let coarse = integrate(1.0 / 32.0);
        let fine = integrate(1.0 / 64.0);
        let exact = Complex::from_polar(1.0, 1.0);
        let coarse_error = (coarse - exact).abs();
        let fine_error = (fine - exact).abs();
        assert!(fine_error < 1e-8, "{fine_error}");
        let factor = coarse_error / fine_error;
        assert!((8.0..32.0).contains(&factor), "factor {factor}");
    }

    /// Bit for bit the reference arithmetic on a fixed right-hand side.
    #[test]
    fn runge_kutta4_matches_the_loop_reference() {
        let f = |t: f64, y: &[Complex]| -> Vec<Complex> {
            vec![
                Complex::new(t, 0.0),
                -Complex::new(0.0, 1.0) * y[1],
                y[0] * y[2],
                Complex::new(1.0 + t * t, 0.0),
                -y[3],
            ]
        };
        let y0 = [
            Complex::ZERO,
            Complex::ONE,
            Complex::ONE,
            Complex::ZERO,
            Complex::new(2.0, 0.0),
        ];
        let mut got = y0;
        let mut stepper = RungeKutta4::new(5);
        for k in 0..10 {
            let t = k as f64 * 0.05;
            stepper.step(|t, y, dy| dy.clone_from_slice(&f(t, y)), t, &mut got, 0.05);
        }
        let mut want = y0;
        for k in 0..10 {
            step_reference(f, k as f64 * 0.05, &mut want, 0.05);
        }
        for (a, (g, w)) in got.iter().zip(want).enumerate() {
            assert_eq!(g.re.to_bits(), w.re.to_bits(), "y[{a}].re");
            assert_eq!(g.im.to_bits(), w.im.to_bits(), "y[{a}].im");
        }
    }

    /// The right-hand side is called four times, at `t`, `t + h / 2`,
    /// `t + h / 2` and `t + h`.
    #[test]
    fn runge_kutta4_calls_the_rhs_four_times() {
        let calls = Cell::new(0u32);
        let mut seen = Cell::new([0.0f64; 4]);
        let mut y = [Complex::ONE];
        let mut stepper = RungeKutta4::new(1);
        let t = 0.25;
        let h = 0.5;
        stepper.step(
            |tt, _y, dy| {
                let n = calls.get();
                seen.get_mut()[n as usize] = tt;
                calls.set(n + 1);
                dy[0] = Complex::ZERO;
            },
            t,
            &mut y,
            h,
        );
        assert_eq!(calls.get(), 4);
        assert_eq!(seen.get(), [t, t + h / 2.0, t + h / 2.0, t + h]);
    }

    /// A state of the wrong length is rejected.
    #[test]
    #[should_panic(expected = "RungeKutta4::step: state length mismatch")]
    fn runge_kutta4_step_length_mismatch_panics() {
        let mut y = [Complex::ONE];
        RungeKutta4::new(2).step(|_t, _y, _dy| {}, 0.0, &mut y, 0.1);
    }

    /// A state without components is rejected.
    #[test]
    #[should_panic(expected = "RungeKutta4::new: dim must be positive")]
    fn runge_kutta4_new_zero_dim_panics() {
        RungeKutta4::new(0);
    }
}
