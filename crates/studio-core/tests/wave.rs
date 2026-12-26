// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Waveform viewer logic (studio#008): result reader, decimation, view, PNG.

// Whole file is test code: helpers may unwrap like the tests (clippy.toml allow-*-in-tests).
#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};

use studio_core::{
    Error, NO_DATA, TimeView, Waveform, format_value, parse_result, read_result, write_png,
};

fn data(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data/results")
        .join(name)
}

#[test]
fn reads_lohuwika_result_with_units_and_default_signals() {
    let loaded = read_result(&data("ladder.csv"));
    assert_eq!(loaded.error, None);
    let wave = loaded.waveform.unwrap();
    assert_eq!(wave.time_name, "time");
    assert_eq!(wave.time_unit, "s");
    let names: Vec<&str> = wave.signals.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(
        names,
        ["v(in)", "v(n1)", "v(n2)", "v(n3)", "v(n4)", "i(v1)"]
    );
    let units: Vec<&str> = wave.signals.iter().map(|s| s.unit).collect();
    assert_eq!(units, ["V", "V", "V", "V", "V", "A"]);
    assert_eq!(wave.len(), 345);
    assert_eq!(wave.default_shown(), [true, true, true, true, false, false]);
}

#[test]
fn two_signals_both_on_no_empty_entries() {
    let wave = read_result(&data("two.csv")).waveform.unwrap();
    assert_eq!(wave.signals.len(), 2);
    assert_eq!(wave.default_shown(), [true, true]);
}

#[test]
fn only_currents_first_four_on() {
    let text = "time,i(a),i(b),i(c),i(d),i(e)\n0,1,2,3,4,5\n";
    let wave = parse_result(Path::new("c.csv"), text).waveform.unwrap();
    assert_eq!(wave.default_shown(), [true, true, true, true, false]);
}

/// R5: the value at every row time is the CSV value, bit for bit.
#[test]
fn cursor_value_equals_csv_value_at_every_row() {
    let text = fs::read_to_string(data("ladder.csv")).unwrap();
    let wave = read_result(&data("ladder.csv")).waveform.unwrap();
    for line in text.lines().skip(1) {
        let cells: Vec<&str> = line.split(',').collect();
        let t: f64 = cells[0].parse().unwrap();
        for (signal, cell) in cells[1..].iter().enumerate() {
            let csv: f64 = cell.parse().unwrap();
            let shown = format_value(wave.value_at(signal, t).unwrap());
            assert_eq!(
                shown.parse::<f64>().unwrap().to_bits(),
                csv.to_bits(),
                "t={t} {cell}"
            );
        }
    }
}

/// C14: between samples the nearest sample, never an interpolated value.
#[test]
fn cursor_between_samples_takes_nearest() {
    let wave = read_result(&data("two.csv")).waveform.unwrap();
    assert_eq!(wave.value_at(0, 0.0004), Some(0.0));
    assert_eq!(wave.value_at(0, 0.0006), Some(0.5));
    // Tie: earlier sample.
    assert_eq!(wave.value_at(0, 0.0005), Some(0.0));
    assert_eq!(wave.value_at(1, 0.0016), Some(0.5));
}

/// C12: outside the data no value, no extrapolation.
#[test]
fn cursor_outside_data_has_no_value() {
    let wave = read_result(&data("two.csv")).waveform.unwrap();
    assert_eq!(wave.value_at(0, -1e-9), None);
    assert_eq!(wave.value_at(0, 0.0021), None);
    assert_eq!(wave.value_at(0, f64::NAN), None);
    assert_eq!(wave.value_at(5, 0.001), None);
}

/// C6
#[test]
fn csv_without_header_is_stu070() {
    let path = data("no-header.csv");
    let loaded = read_result(&path);
    assert!(loaded.waveform.is_none());
    let error = loaded.error.unwrap();
    assert_eq!(error.code(), "STU070");
    assert_eq!(
        error.to_string(),
        format!("result {} cannot be read: header missing", path.display())
    );
}

#[test]
fn missing_file_is_stu070_with_reason() {
    let path = data("missing.csv");
    let reason = fs::read(&path).unwrap_err().to_string();
    let error = read_result(&path).error.unwrap();
    assert_eq!(
        error,
        Error::ResultUnreadable {
            path: path.clone(),
            reason: reason.clone()
        }
    );
    assert_eq!(
        error.to_string(),
        format!("result {} cannot be read: {reason}", path.display())
    );
}

#[test]
fn operating_point_and_empty_text_are_stu070() {
    let op = parse_result(Path::new("op.csv"), "name,value,unit\nv(a),1,V\n");
    assert!(op.waveform.is_none());
    assert_eq!(
        op.error.unwrap().to_string(),
        "result op.csv cannot be read: operating point result (.op), no waveform"
    );
    let empty = parse_result(Path::new("e.csv"), "");
    assert_eq!(
        empty.error.unwrap().to_string(),
        "result e.csv cannot be read: header missing"
    );
}

/// C7: line 50 is bad; rows of lines 2 to 49 stay.
#[test]
fn not_a_number_keeps_rows_before() {
    let path = data("bad-line50.csv");
    let loaded = read_result(&path);
    let error = loaded.error.unwrap();
    assert_eq!(error.code(), "STU071");
    assert_eq!(
        error.to_string(),
        format!("result {} line 50: not a number 'abc'", path.display())
    );
    let wave = loaded.waveform.unwrap();
    assert_eq!(wave.len(), 48);
    assert_eq!(wave.value_at(0, 4.7e-5), Some(4.7));
    assert_eq!(wave.span(), Some((0.0, 4.7e-5)));
}

#[test]
fn wrong_cell_count_is_stu073() {
    let loaded = parse_result(Path::new("r.csv"), "time,v(a)\n0,1\n1,2,3\n2,3\n");
    assert_eq!(
        loaded.error.unwrap().to_string(),
        "result r.csv line 3: expected 2 values, found 3"
    );
    assert_eq!(loaded.waveform.unwrap().len(), 1);
}

/// studio#009: a co-simulation stopped by its endpoint ends with
/// `# stopped at <t> s` (LoHuWiKa `docs/api/cosim.md`, "Errors").
#[test]
fn stopped_line_of_partial_cosim_is_no_sample() {
    let loaded = parse_result(
        Path::new("p.csv"),
        "time,v(a)\n0,1\n1e-4,2\n# stopped at 1e-4 s\n",
    );
    assert_eq!(loaded.error, None);
    let wave = loaded.waveform.unwrap();
    assert_eq!(wave.len(), 2);
    assert_eq!(wave.span(), Some((0.0, 1e-4)));
}

#[test]
fn other_comment_line_is_still_an_error() {
    let loaded = parse_result(Path::new("p.csv"), "time\n0\n# note\n1\n");
    assert_eq!(
        loaded.error.unwrap().to_string(),
        "result p.csv line 3: not a number '# note'"
    );
    assert_eq!(loaded.waveform.unwrap().len(), 1);
}

/// C8
#[test]
fn header_only_is_no_data() {
    let loaded = read_result(&data("header-only.csv"));
    assert_eq!(loaded.error, None);
    let wave = loaded.waveform.unwrap();
    assert!(wave.is_empty());
    assert_eq!(wave.signals.len(), 2);
    assert_eq!(NO_DATA, "no data in result");
}

#[test]
fn lohuwika_special_numbers_are_read() {
    let wave = parse_result(Path::new("n.csv"), "time,v(a)\n0,nan\n1,-inf\n2,-0\n")
        .waveform
        .unwrap();
    assert!(wave.signals[0].values[0].is_nan());
    assert_eq!(wave.signals[0].values[1], f64::NEG_INFINITY);
    assert_eq!(wave.signals[0].values[2].to_bits(), (-0.0f64).to_bits());
}

fn spike_wave() -> Waveform {
    let n = 1_000_000;
    let time: Vec<f64> = (0..n).map(|i| i as f64 * 1e-9).collect();
    let mut values = vec![0.0; n];
    values[543_210] = 3.3;
    values[123_457] = -1.25;
    Waveform::new("time", time, vec![("v(a)".to_string(), values)])
}

/// C13: a 1-sample spike in 1e6 points keeps its full height.
#[test]
fn spike_survives_decimation() {
    let wave = spike_wave();
    let (t0, t1) = wave.span().unwrap();
    for width in [1000, 1920, 333] {
        let columns = wave.columns(0, t0, t1, width);
        assert_eq!(columns.len(), width);
        let top = columns
            .iter()
            .flatten()
            .map(|c| c.1)
            .fold(f64::MIN, f64::max);
        let bottom = columns
            .iter()
            .flatten()
            .map(|c| c.0)
            .fold(f64::MAX, f64::min);
        assert_eq!(top, 3.3, "width {width}");
        assert_eq!(bottom, -1.25, "width {width}");
        // Exactly one column holds the spike.
        assert_eq!(columns.iter().flatten().filter(|c| c.1 == 3.3).count(), 1);
    }
    // Zoomed in around the spike: still there.
    let t = 543_210.0 * 1e-9;
    let columns = wave.columns(0, t - 1e-6, t + 1e-6, 50);
    assert!(columns.iter().flatten().any(|c| c.1 == 3.3));
}

#[test]
fn columns_on_all_cores_equal_one_by_one() {
    let wave = spike_wave();
    let (t0, t1) = wave.span().unwrap();
    let edges = wave.column_edges(t0, t1, 777);
    assert_eq!(edges.len(), 778);
    assert_eq!((edges[0], edges[777]), (0, wave.len()));
    let many = wave.columns_many(&[0, 0, 0], &edges);
    assert_eq!(many.len(), 3);
    for columns in many {
        assert_eq!(columns, wave.columns_between(0, &edges));
    }
    assert!(wave.columns_many(&[], &edges).is_empty());
}

#[test]
fn columns_without_samples_are_none() {
    let wave = read_result(&data("two.csv")).waveform.unwrap();
    let columns = wave.columns(0, 0.0, 0.002, 4);
    assert_eq!(
        columns,
        [Some((0.0, 0.0)), None, Some((0.5, 0.5)), Some((1.0, 1.0))]
    );
    assert!(wave.columns(9, 0.0, 0.002, 4).is_empty());
}

/// C2 in core: zoom box, then fit all.
#[test]
fn zoom_box_then_fit_all() {
    let mut view = TimeView::new(0.0, 5e-3);
    assert!(view.zoom_box(2e-3, 1e-3));
    assert_eq!(view.range(), (1e-3, 2e-3));
    view.fit_all();
    assert_eq!(view.range(), (0.0, 5e-3));
}

/// C11: a box of zero width changes nothing.
#[test]
fn zoom_box_zero_width_unchanged() {
    let mut view = TimeView::new(0.0, 5e-3);
    assert!(view.zoom_box(1e-3, 2e-3));
    assert!(!view.zoom_box(1.5e-3, 1.5e-3));
    assert!(!view.zoom_box(f64::NAN, 1e-3));
    assert!(!view.zoom_box(6e-3, 7e-3), "outside the data");
    assert_eq!(view.range(), (1e-3, 2e-3));
}

#[test]
fn wheel_zoom_and_pan_stay_inside() {
    let mut view = TimeView::new(0.0, 10.0);
    view.zoom_at(5.0, 0.5);
    assert_eq!(view.range(), (2.5, 7.5));
    view.pan(100.0);
    assert_eq!(view.range(), (5.0, 10.0));
    view.pan(-100.0);
    assert_eq!(view.range(), (0.0, 5.0));
    view.zoom_at(1.0, 100.0);
    assert_eq!(view.range(), (0.0, 10.0), "never wider than all data");
    view.zoom_at(5.0, 0.0);
    view.zoom_at(5.0, f64::NAN);
    assert_eq!(view.range(), (0.0, 10.0));
    let x = view.x_at(2.5, 100.0, 400.0);
    assert_eq!(x, 200.0);
    assert_eq!(view.time_at(x, 100.0, 400.0), 2.5);
}

#[test]
fn cursors_delta() {
    let mut view = TimeView::new(0.0, 1.0);
    assert_eq!(view.delta(), None);
    view.set_cursor(0, Some(0.25));
    view.set_cursor(1, Some(0.75));
    assert_eq!(view.delta(), Some(0.5));
    view.set_cursor(1, Some(f64::INFINITY));
    assert_eq!(view.cursor(1), None);
    view.set_cursor(7, Some(1.0));
    assert_eq!(view.delta(), None);
}

fn png_size(bytes: &[u8]) -> (u32, u32) {
    assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n");
    let w = u32::from_be_bytes(bytes[16..20].try_into().unwrap());
    let h = u32::from_be_bytes(bytes[20..24].try_into().unwrap());
    (w, h)
}

#[test]
fn png_written_with_size() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("view.png");
    write_png(&path, 3, 2, &[200; 3 * 2 * 4]).unwrap();
    assert_eq!(png_size(&fs::read(&path).unwrap()), (3, 2));
}

/// C15 in core.
#[test]
fn png_to_missing_folder_is_stu072() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("no-folder").join("view.png");
    let reason = fs::File::create(&path).unwrap_err().to_string();
    let error = write_png(&path, 1, 1, &[0; 4]).unwrap_err();
    assert_eq!(error.code(), "STU072");
    assert_eq!(
        error.to_string(),
        format!("cannot write {}: {reason}", path.display())
    );
    assert!(!path.exists());
}

#[test]
fn png_with_wrong_data_length_leaves_no_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("view.png");
    let error = write_png(&path, 2, 2, &[0; 4]).unwrap_err();
    assert_eq!(error.code(), "STU072");
    assert!(!path.exists());
}
