//
// Project : Fir (西湖)
// File    : src/parallel/panics.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : the panic of a chunk, kept for the caller to resume
//

use std::any::Any;
use std::panic::AssertUnwindSafe;
use std::sync::{Mutex, PoisonError};

use std::panic::catch_unwind;

/// The panic of the first chunk that panicked in the order of the items,
/// for the caller to resume once every chunk has run.
#[derive(Default)]
pub(super) struct Panics(Mutex<Option<(usize, Box<dyn Any + Send>)>>);

impl Panics {
    /// Keeps the panic of the chunk at `start`, unless a chunk before it
    /// panicked already.
    ///
    /// `start` is the first item of the chunk and `payload` its panic.
    pub(super) fn keep(&self, start: usize, payload: Box<dyn Any + Send>) {
        let mut first = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if first.as_ref().is_none_or(|(s, _)| start < *s) {
            *first = Some((start, payload));
        }
    }

    /// Takes the panic kept, if a chunk panicked.
    pub(super) fn take(&self) -> Option<Box<dyn Any + Send>> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
            .map(|(_, payload)| payload)
    }
}

/// Runs the closure on one chunk, and returns whether it panicked: the
/// panic goes to `panics`.
///
/// `f` is the closure, `start` the first item of the chunk, `chunk` the
/// part of `states` that starts there, `workspace` the workspace of the
/// worker and `panics` where the panic goes.
pub(super) fn step<F, T, W>(
    f: &F,
    start: usize,
    chunk: &mut [T],
    workspace: &mut W,
    panics: &Panics,
) -> bool
where
    F: Fn(usize, &mut [T], &mut W),
{
    match catch_unwind(AssertUnwindSafe(|| f(start, chunk, workspace))) {
        Ok(()) => false,
        Err(payload) => {
            panics.keep(start, payload);
            true
        }
    }
}
