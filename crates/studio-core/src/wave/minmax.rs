// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Min/max pyramid of one signal: min and max of any sample range in
//! O(32 * levels) steps, so a redraw does not scan all samples (R4).

/// Entries per block of the next level.
const BLOCK: usize = 16;

/// Levels above the raw samples: level `k` (from 1) holds min and max of
/// blocks of `16^k` samples.
#[derive(Clone, Debug, Default)]
pub(crate) struct MinMax {
    levels: Vec<(Vec<f64>, Vec<f64>)>,
}

impl MinMax {
    pub(crate) fn new(values: &[f64]) -> Self {
        let mut levels: Vec<(Vec<f64>, Vec<f64>)> = Vec::new();
        loop {
            let (mins, maxs) = levels
                .last()
                .map_or((values, values), |(lo, hi)| (lo.as_slice(), hi.as_slice()));
            if mins.len() <= BLOCK {
                break;
            }
            let next_min: Vec<f64> = mins
                .chunks(BLOCK)
                .map(|c| c.iter().copied().fold(f64::INFINITY, f64::min))
                .collect();
            let next_max: Vec<f64> = maxs
                .chunks(BLOCK)
                .map(|c| c.iter().copied().fold(f64::NEG_INFINITY, f64::max))
                .collect();
            levels.push((next_min, next_max));
        }
        Self { levels }
    }

    /// Min and max of `values[l..r]`; `None` when empty or only NaN.
    pub(crate) fn range(&self, values: &[f64], l: usize, r: usize) -> Option<(f64, f64)> {
        let r = r.min(values.len());
        if l >= r {
            return None;
        }
        let mut acc = (f64::INFINITY, f64::NEG_INFINITY);
        self.query(values, 0, l, r, &mut acc);
        // Only NaN: nothing found. A real +-inf sample gives lo <= hi.
        (acc.0 <= acc.1).then_some(acc)
    }

    fn query(&self, values: &[f64], level: usize, l: usize, r: usize, acc: &mut (f64, f64)) {
        let (mins, maxs) = match level.checked_sub(1).and_then(|k| self.levels.get(k)) {
            Some((mins, maxs)) => (mins.as_slice(), maxs.as_slice()),
            None => (values, values),
        };
        let bl = l.div_ceil(BLOCK);
        let br = r / BLOCK;
        if level >= self.levels.len() || r - l < 2 * BLOCK || bl >= br {
            scan(mins, maxs, l, r, acc);
            return;
        }
        scan(mins, maxs, l, bl * BLOCK, acc);
        scan(mins, maxs, br * BLOCK, r, acc);
        self.query(values, level + 1, bl, br, acc);
    }
}

fn scan(mins: &[f64], maxs: &[f64], l: usize, r: usize, acc: &mut (f64, f64)) {
    // `<` and `>` are false for NaN: NaN samples are skipped.
    if let Some(lo) = mins.get(l..r) {
        for &v in lo {
            if v < acc.0 {
                acc.0 = v;
            }
        }
    }
    if let Some(hi) = maxs.get(l..r) {
        for &v in hi {
            if v > acc.1 {
                acc.1 = v;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn brute(values: &[f64], l: usize, r: usize) -> Option<(f64, f64)> {
        let v = values.get(l..r)?;
        let lo = v.iter().copied().fold(f64::INFINITY, f64::min);
        let hi = v.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        (lo <= hi).then_some((lo, hi))
    }

    #[test]
    fn equals_brute_force_on_many_ranges() {
        // Deterministic pseudo-random values, 3 levels.
        let mut x: u64 = 12345;
        let values: Vec<f64> = (0..300_000)
            .map(|_| {
                x = x
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                (x >> 11) as f64 / (1u64 << 53) as f64 - 0.5
            })
            .collect();
        let mm = MinMax::new(&values);
        assert_eq!(mm.levels.len(), 4);
        for (l, r) in [
            (0, 300_000),
            (1, 299_999),
            (63, 65),
            (15, 17),
            (16, 256),
            (64, 4096),
            (100, 250_123),
            (4095, 4097 + 64 * 64 * 3),
            (5, 5),
        ] {
            assert_eq!(mm.range(&values, l, r), brute(&values, l, r), "{l}..{r}");
        }
    }

    #[test]
    fn nan_only_is_none_and_nan_is_skipped() {
        let values = vec![f64::NAN; 200];
        assert_eq!(MinMax::new(&values).range(&values, 0, 200), None);
        let mut values = vec![1.0; 200];
        values[7] = f64::NAN;
        values[150] = -2.0;
        assert_eq!(
            MinMax::new(&values).range(&values, 0, 200),
            Some((-2.0, 1.0))
        );
    }
}
