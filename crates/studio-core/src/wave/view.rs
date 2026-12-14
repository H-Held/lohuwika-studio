// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Visible time range and the two cursors (R2, R3).

/// Shortest visible span as part of the full span.
const MIN_SPAN: f64 = 1e-9;

/// Visible time range inside the full range of the result, and two cursors.
#[derive(Clone, Debug, PartialEq)]
pub struct TimeView {
    full: (f64, f64),
    start: f64,
    end: f64,
    cursors: [Option<f64>; 2],
}

impl TimeView {
    /// Full range `first..=last`; a single time gets a small range around it.
    pub fn new(first: f64, last: f64) -> Self {
        let full = if last > first {
            (first, last)
        } else {
            let pad = (first.abs() * 1e-6).max(1e-12);
            (first - pad, first + pad)
        };
        Self {
            full,
            start: full.0,
            end: full.1,
            cursors: [None; 2],
        }
    }

    /// Visible `(start, end)`.
    pub const fn range(&self) -> (f64, f64) {
        (self.start, self.end)
    }

    pub const fn full(&self) -> (f64, f64) {
        self.full
    }

    /// "Fit all": the full range.
    pub const fn fit_all(&mut self) {
        (self.start, self.end) = self.full;
    }

    fn full_span(&self) -> f64 {
        self.full.1 - self.full.0
    }

    /// Zoom to the box `a..b` (any order), cut to the full range. A box
    /// narrower than the shortest span or not finite changes nothing: `false`.
    pub fn zoom_box(&mut self, a: f64, b: f64) -> bool {
        let lo = a.min(b).max(self.full.0);
        let hi = a.max(b).min(self.full.1);
        if !(lo.is_finite() && hi.is_finite()) || hi - lo < self.full_span() * MIN_SPAN {
            return false;
        }
        self.start = lo;
        self.end = hi;
        true
    }

    /// Zoom by `factor` (below 1: in) around time `center`.
    pub fn zoom_at(&mut self, center: f64, factor: f64) {
        if !(factor.is_finite() && factor > 0.0 && center.is_finite()) {
            return;
        }
        let span = self.end - self.start;
        let new_span = (span * factor).clamp(self.full_span() * MIN_SPAN, self.full_span());
        let part = ((center - self.start) / span).clamp(0.0, 1.0);
        self.start = center - part * new_span;
        self.end = self.start + new_span;
        self.keep_inside();
    }

    /// Move the range by `dt`, never out of the full range.
    pub fn pan(&mut self, dt: f64) {
        if !dt.is_finite() {
            return;
        }
        self.start += dt;
        self.end += dt;
        self.keep_inside();
    }

    fn keep_inside(&mut self) {
        let span = self.end - self.start;
        if self.start < self.full.0 {
            self.start = self.full.0;
            self.end = self.start + span;
        }
        if self.end > self.full.1 {
            self.end = self.full.1;
            self.start = (self.end - span).max(self.full.0);
        }
    }

    /// Time at x position `x` of an area starting at `left`, `width` wide.
    pub fn time_at(&self, x: f64, left: f64, width: f64) -> f64 {
        self.start + (x - left) / width * (self.end - self.start)
    }

    /// X position of time `t`, inverse of [`Self::time_at`].
    pub fn x_at(&self, t: f64, left: f64, width: f64) -> f64 {
        left + (t - self.start) / (self.end - self.start) * width
    }

    /// Cursor 1 (`0`) or 2 (`1`).
    pub fn cursor(&self, index: usize) -> Option<f64> {
        self.cursors.get(index).copied().flatten()
    }

    /// Sets cursor 1 (`0`) or 2 (`1`); not finite: removed.
    pub fn set_cursor(&mut self, index: usize, t: Option<f64>) {
        if let Some(slot) = self.cursors.get_mut(index) {
            *slot = t.filter(|t| t.is_finite());
        }
    }

    /// Cursor 2 minus cursor 1.
    pub fn delta(&self) -> Option<f64> {
        Some(self.cursor(1)? - self.cursor(0)?)
    }
}
