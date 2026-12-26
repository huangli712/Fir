//
// Project : Fir (西湖)
// File    : src/math/grid.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : grids of a constant step
//

/// Stepped grid: the `count` points `start + step * k`, `k` running from
/// zero.
///
/// `start` is the first point, `step` the spacing and `count` the number
/// of points; `count = 0` gives an empty grid.
pub fn stepped_grid(start: f64, step: f64, count: usize) -> Vec<f64> {
    (0..count).map(|k| start + step * k as f64).collect()
}

/// Stepped grid from `first` towards `last`: the points
/// `first + step * k`, `k` running from zero to `(last - first) / step`
/// rounded to the nearest integer.
///
/// `first` is the first point, `last` the end the grid stops at or just
/// past and `step` the spacing, of the sign of `last - first`. `last` is
/// a point of the grid when `(last - first) / step` is an integer, and
/// the grid has a single point when `last` lies less than half a step
/// away from `first`.
///
/// # Panics
///
/// Panics when `step` is zero or not finite, or when `(last - first) /
/// step` is negative, not finite or too large for a `usize`.
pub fn grid(first: f64, last: f64, step: f64) -> Vec<f64> {
    assert!(
        step.is_finite() && step != 0.0,
        "grid: the step must be finite and non-zero"
    );
    let steps = (last - first) / step;
    let n = steps.round();
    assert!(
        steps.is_finite() && steps >= 0.0 && n < usize::MAX as f64,
        "grid: {last} is not reached from {first} by steps of {step}"
    );
    stepped_grid(first, step, n as usize + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `stepped_grid` on literal cases: ascending, descending, of one
    /// point and empty.
    #[test]
    fn stepped_grid_literal_cases() {
        assert_eq!(stepped_grid(1.0, 0.5, 5), vec![1.0, 1.5, 2.0, 2.5, 3.0]);
        assert_eq!(stepped_grid(0.0, -1.0, 3), vec![0.0, -1.0, -2.0]);
        assert_eq!(stepped_grid(2.0, 1.0, 1), vec![2.0]);
        assert_eq!(stepped_grid(2.0, 1.0, 0), vec![]);
    }

    /// `grid` ends exactly on `last` when `last` is a whole number of
    /// steps away, with either sign of the step.
    #[test]
    fn grid_reaches_last_exactly() {
        assert_eq!(grid(0.5, 3.5, 1.0), vec![0.5, 1.5, 2.5, 3.5]);
        assert_eq!(grid(3.0, 0.0, -1.0), vec![3.0, 2.0, 1.0, 0.0]);
    }

    /// The number of steps is rounded to the nearest integer: the grid
    /// stops before or runs past `last`, and a single point is returned
    /// when `last` lies less than half a step away.
    #[test]
    fn grid_rounds_the_number_of_steps() {
        assert_eq!(grid(0.0, 2.4, 1.0), vec![0.0, 1.0, 2.0]);
        assert_eq!(grid(0.0, 2.6, 1.0), vec![0.0, 1.0, 2.0, 3.0]);
        assert_eq!(grid(0.0, 0.4, 1.0), vec![0.0]);
        assert_eq!(grid(0.0, 0.5, 1.0), vec![0.0, 1.0]);
    }

    /// `grid` is the `stepped_grid` of the rounded number of steps.
    #[test]
    fn grid_is_a_stepped_grid() {
        for (first, last, step) in [(0.0, 10.0, 0.25), (-1.0, 2.0, 0.3), (5.0, -5.0, -1.5)] {
            let g = grid(first, last, step);
            let n = ((last - first) / step).round() as usize;
            assert_eq!(g.len(), n + 1);
            assert_eq!(g, stepped_grid(first, step, n + 1));
        }
    }

    /// A zero or non-finite step is rejected.
    #[test]
    #[should_panic(expected = "grid: the step must be finite and non-zero")]
    fn grid_zero_step_panics() {
        let _ = grid(0.0, 1.0, 0.0);
    }

    /// An end that lies behind the first point, or too far away, is
    /// rejected.
    #[test]
    #[should_panic(expected = "grid: 0 is not reached from 1 by steps of 0.5")]
    fn grid_end_behind_first_panics() {
        let _ = grid(1.0, 0.0, 0.5);
    }

    /// A step in the wrong direction is rejected even for a short interval.
    #[test]
    #[should_panic(expected = "grid: -0.25 is not reached from 0 by steps of 1")]
    fn grid_wrong_direction_within_half_a_step_panics() {
        let _ = grid(0.0, -0.25, 1.0);
    }

    /// An infinite end is rejected.
    #[test]
    #[should_panic(expected = "grid: inf is not reached from 0 by steps of 1")]
    fn grid_infinite_end_panics() {
        let _ = grid(0.0, f64::INFINITY, 1.0);
    }
}
