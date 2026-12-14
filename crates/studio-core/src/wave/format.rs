// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Number texts of the viewer: exact values for cursors, SI labels for axes.

/// Shortest text that reads back as exactly `v` (R5: the CSV value, no
/// rounding). Exponent form below 1e-4 and from 1e15.
pub fn format_value(v: f64) -> String {
    let a = v.abs();
    if v == 0.0 || !v.is_finite() || (1e-4..1e15).contains(&a) {
        format!("{v}")
    } else {
        format!("{v:e}")
    }
}

/// `<value> <unit>`, or only the value without a unit.
pub fn with_unit(v: f64, unit: &str) -> String {
    if unit.is_empty() {
        format_value(v)
    } else {
        format!("{} {unit}", format_value(v))
    }
}

/// Axis ticks: multiples of 1, 2 or 5 times a power of ten in `min..=max`,
/// at most about `count`. Returns the ticks and the step. Empty for an
/// empty or not finite range.
pub fn nice_ticks(min: f64, max: f64, count: usize) -> (Vec<f64>, f64) {
    let span = max - min;
    if !span.is_finite() || span <= 0.0 || count == 0 {
        return (Vec::new(), 0.0);
    }
    let raw = span / count as f64;
    let power = 10f64.powf(raw.log10().floor());
    let step = [1.0, 2.0, 5.0, 10.0]
        .into_iter()
        .map(|m| m * power)
        .find(|s| *s >= raw)
        .unwrap_or(10.0 * power);
    let first = (min / step).ceil();
    let last = (max / step).floor();
    if !(first.is_finite() && last.is_finite()) || last - first > 1000.0 {
        return (Vec::new(), 0.0);
    }
    let ticks = (0..=(last - first) as i64)
        .map(|k| (first + k as f64) * step)
        .collect();
    (ticks, step)
}

const PREFIXES: [(i32, &str); 10] = [
    (-15, "f"),
    (-12, "p"),
    (-9, "n"),
    (-6, "µ"),
    (-3, "m"),
    (0, ""),
    (3, "k"),
    (6, "M"),
    (9, "G"),
    (12, "T"),
];

/// Axis label of tick `v` with SI prefix, e.g. `1.5 ms`. The prefix follows
/// `max_abs` (largest tick of the axis), the decimals follow `step`.
pub fn si_label(v: f64, step: f64, max_abs: f64, unit: &str) -> String {
    let exp = if max_abs > 0.0 && max_abs.is_finite() {
        ((max_abs.log10() / 3.0).floor() * 3.0).clamp(-15.0, 12.0) as i32
    } else {
        0
    };
    let prefix = PREFIXES
        .iter()
        .find(|(e, _)| *e == exp)
        .map_or("", |(_, p)| p);
    let scale = 10f64.powi(exp);
    let scaled_step = step / scale;
    let decimals = if scaled_step > 0.0 && scaled_step.is_finite() {
        (-scaled_step.log10().floor()).clamp(0.0, 9.0) as usize
    } else {
        0
    };
    let mut scaled = v / scale;
    if scaled.abs() < scaled_step * 1e-6 {
        scaled = 0.0;
    }
    let number = format!("{scaled:.decimals$}");
    let unit = format!("{prefix}{unit}");
    if unit.is_empty() {
        number
    } else {
        format!("{number} {unit}")
    }
}

/// `v` with 4 significant digits and an SI prefix, e.g. `666.7 Hz`,
/// `1.500 kHz` (studio#028). `-` for 0 and not finite values.
pub fn si_value(v: f64, unit: &str) -> String {
    if v == 0.0 || !v.is_finite() {
        return "-".to_string();
    }
    // Round to 4 significant digits first, so 999.96 gives 1.000 k.
    let r: f64 = format!("{v:.3e}").parse().unwrap_or(v);
    let exp = ((r.abs().log10() / 3.0).floor() * 3.0).clamp(-15.0, 12.0) as i32;
    let scaled = r / 10f64.powi(exp);
    // 1e-12: 0.1 / 1e-3 may give 99.99999999999999.
    let digits = (scaled.abs() * (1.0 + 1e-12))
        .log10()
        .floor()
        .clamp(0.0, 3.0) as usize;
    let decimals = 3 - digits;
    let number = format!("{scaled:.decimals$}");
    let prefix = PREFIXES
        .iter()
        .find(|(e, _)| *e == exp)
        .map_or("", |(_, p)| p);
    let unit = format!("{prefix}{unit}");
    if unit.is_empty() {
        number
    } else {
        format!("{number} {unit}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn value_text_reads_back_exactly() {
        for text in [
            "0.001",
            "1e-05",
            "-2.5e+12",
            "0.3333333333",
            "4.999999998",
            "-0",
        ] {
            let v: f64 = text.parse().unwrap();
            let shown = format_value(v);
            assert_eq!(
                shown.parse::<f64>().unwrap().to_bits(),
                v.to_bits(),
                "{shown}"
            );
        }
        assert_eq!(format_value(1e-5), "1e-5");
        assert_eq!(format_value(0.001), "0.001");
        assert_eq!(with_unit(2.5, "V"), "2.5 V");
        assert_eq!(with_unit(2.5, ""), "2.5");
    }

    #[test]
    fn ticks_and_labels() {
        let (ticks, step) = nice_ticks(0.0, 5e-3, 5);
        assert_eq!(step, 1e-3);
        assert_eq!(ticks.len(), 6);
        assert_eq!(si_label(ticks[2], step, 5e-3, "s"), "2 ms");
        assert_eq!(si_label(1.5e-3, 5e-4, 5e-3, "s"), "1.5 ms");
        assert_eq!(si_label(0.0, 0.5, 2.0, "V"), "0.0 V");
        assert_eq!(nice_ticks(1.0, 1.0, 5).0, Vec::<f64>::new());
        assert_eq!(nice_ticks(0.0, f64::INFINITY, 5).0, Vec::<f64>::new());
    }

    #[test]
    fn si_value_four_digits_with_prefix() {
        assert_eq!(si_value(1.0 / 1.5e-3, "Hz"), "666.7 Hz");
        assert_eq!(si_value(1500.0, "Hz"), "1.500 kHz");
        assert_eq!(si_value(1.0 / 3e-6, "Hz"), "333.3 kHz");
        assert_eq!(si_value(12.345_678, "Hz"), "12.35 Hz");
        assert_eq!(si_value(999.96, "Hz"), "1.000 kHz");
        assert_eq!(si_value(9.99996, "Hz"), "10.00 Hz");
        assert_eq!(si_value(0.1, "s"), "100.0 ms");
        assert_eq!(si_value(-2.5e-3, "A"), "-2.500 mA");
        assert_eq!(si_value(1500.0, ""), "1.500 k");
    }

    #[test]
    fn si_value_no_number_is_dash() {
        assert_eq!(si_value(0.0, "Hz"), "-");
        assert_eq!(si_value(f64::INFINITY, "Hz"), "-");
        assert_eq!(si_value(f64::NAN, "Hz"), "-");
        // Beyond T: stays at T, more digits before the point.
        assert_eq!(si_value(5e15, "Hz"), "5000 THz");
    }
}
