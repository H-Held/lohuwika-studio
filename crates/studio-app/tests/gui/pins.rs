// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Pins and UART of a firmware run in the waveform panel (studio#010).

use egui_kittest::kittest::Queryable as _;
use lohuwika_studio::{App, NO_UART, PINS_HEADING, UART_HEADING, UART_HEX};

use super::*;

fn data(folder: &str, name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../studio-core/tests/data")
        .join(folder)
        .join(name)
}

/// Finished run with `ladder.csv` (0 to 5 ms), the pin map and the events
/// file `events`; `None`: the file is missing.
fn firmware_run(events: Option<&str>) -> (tempfile::TempDir, Harness<'static, App>, PathBuf) {
    let (parent, mut harness, calls) = run_harness(None);
    harness.set_size(eframe::egui::vec2(1400.0, 1200.0));
    harness.get_by_label("rc.cir").click();
    harness.run();
    click(&mut harness, "Run");
    let result = parent.path().join("Runs").join("results").join("fw.csv");
    fs::copy(data("results", "ladder.csv"), &result).unwrap();
    fs::copy(
        data("events", "cosim.toml"),
        result.with_extension("cosim.toml"),
    )
    .unwrap();
    if let Some(events) = events {
        fs::copy(
            data("events", events),
            result.with_extension("events.jsonl"),
        )
        .unwrap();
    }
    calls.lock().unwrap().end = Some(RunEvent::Finished {
        result: result.clone(),
    });
    harness.run();
    (parent, harness, result)
}

fn row_labels(harness: &Harness<'_, App>) -> Vec<String> {
    let rows = harness.state().waveform().pin_rows();
    rows.iter().map(|(label, _)| label.clone()).collect()
}

fn cursor(harness: &Harness<'_, App>) -> Option<f64> {
    harness.state().waveform().view().unwrap().cursor(0)
}

/// C1, C5: one row with 20 edges, under the curves, as wide as they are.
#[test]
fn pins_one_row_under_the_curves() {
    let (_parent, harness, _) = firmware_run(Some("edges.jsonl"));
    let panel = harness.state().waveform();
    assert_eq!(panel.events_error(), None);
    assert_eq!(row_labels(&harness), ["GPIO2 (led_a)"]);
    assert_eq!(panel.pin_events().rows[0].edges(0.0, 5e-3, 100).len(), 20);
    harness.get_by_label(PINS_HEADING);
    let (area, row) = (panel.data_rect().unwrap(), panel.pin_rows()[0].1);
    assert_eq!((row.left(), row.right()), (area.left(), area.right()));
    assert!(row.top() > area.center().y && row.bottom() <= area.bottom());
    // TC-011-1: no UART bytes: the console says it.
    harness.get_by_label(UART_HEADING);
    harness.get_by_label(NO_UART);
}

/// C2, C3, C8: lines of the console, hex view.
#[test]
fn pins_console_text_and_hex() {
    let (_parent, mut harness, _) = firmware_run(Some("demo.jsonl"));
    harness.get_by_label("0.0011 s  GPIO43 (tx) sent: tick 0");
    harness.get_by_label("0.0015 s  GPIO44 (rx) received: go\\x07");
    harness.get_by_label("0.0021 s  GPIO43 (tx) sent: tick \\xFF1");
    harness.get_by_label(UART_HEX).click();
    harness.run();
    harness.get_by_label("0.0015 s  GPIO44 (rx) received: 67 6F 07 0A");
    assert!(
        harness
            .query_by_label("0.0011 s  GPIO43 (tx) sent: tick 0")
            .is_none()
    );
}

/// C4: a click on a line sets cursor 1 to its time; the pins show their
/// levels there.
#[test]
fn pins_click_on_a_line_moves_the_cursor() {
    let (_parent, mut harness, _) = firmware_run(Some("demo.jsonl"));
    assert_eq!(cursor(&harness), None);
    harness
        .get_by_label("0.0015 s  GPIO44 (rx) received: go\\x07")
        .click();
    harness.run();
    assert_eq!(cursor(&harness), Some(0.0015));
    let level = |a: &str| [a.to_string(), "-".to_string()];
    assert_eq!(
        harness.state().waveform().pin_readout(),
        [
            ("GPIO2 (led_a)".to_string(), level("high")),
            ("GPIO9 (no net)".to_string(), level("low")),
        ]
    );
}

/// C9: a click on the heading leaves the cursor.
#[test]
fn pins_click_on_the_heading_changes_nothing() {
    let (_parent, mut harness, _) = firmware_run(Some("demo.jsonl"));
    harness
        .get_by_label("0.0011 s  GPIO43 (tx) sent: tick 0")
        .click();
    harness.run();
    let pos = harness.get_by_label(UART_HEADING).rect().center();
    harness.event(eframe::egui::Event::PointerMoved(pos));
    for pressed in [true, false] {
        harness.event(eframe::egui::Event::PointerButton {
            pos,
            button: eframe::egui::PointerButton::Primary,
            pressed,
            modifiers: eframe::egui::Modifiers::NONE,
        });
    }
    harness.run();
    assert_eq!(cursor(&harness), Some(0.0011));
}

/// C6: events file missing: error text, the curves stay.
#[test]
fn pins_missing_events_file() {
    let (_parent, harness, result) = firmware_run(None);
    let path = result.with_extension("events.jsonl");
    harness.get_by_label(&format!(
        "error STU090: no pin events for this run (file {} missing)",
        path.display()
    ));
    let panel = harness.state().waveform();
    assert_eq!(panel.error(), None);
    assert!(panel.shown().contains(&true) && panel.plot_rect().is_some());
    assert!(panel.pin_rows().is_empty());
}

/// C7: a bad line: error text, the lines before it are shown.
#[test]
fn pins_bad_line() {
    let (_parent, harness, result) = firmware_run(Some("bad-line-7.jsonl"));
    let path = result.with_extension("events.jsonl");
    harness.get_by_label(&format!(
        "error STU091: events {} line 7: not JSON (column 17)",
        path.display()
    ));
    assert_eq!(row_labels(&harness), ["GPIO2 (led_a)"]);
    let events = harness.state().waveform().pin_events();
    assert_eq!(events.rows[0].edges(0.0, 5e-3, 100).len(), 6);
}

/// A row goes with its checkbox; the rows of a run go with the next result.
#[test]
fn pins_checkbox_and_next_result() {
    let (_parent, mut harness, result) = firmware_run(Some("demo.jsonl"));
    assert_eq!(row_labels(&harness), ["GPIO2 (led_a)", "GPIO9 (no net)"]);
    // The table right of the plot has the same names.
    harness
        .get_by_role_and_label(Role::CheckBox, "GPIO2 (led_a)")
        .click();
    harness.run();
    assert_eq!(row_labels(&harness), ["GPIO9 (no net)"]);
    // A run without firmware.
    let other = result.with_file_name("plain.csv");
    fs::copy(&result, &other).unwrap();
    harness.state_mut().waveform_mut().open(&other);
    harness.run();
    let panel = harness.state().waveform();
    assert_eq!(panel.events_error(), None);
    assert!(panel.pin_rows().is_empty() && panel.pin_readout().is_empty());
    assert!(harness.query_by_label(UART_HEADING).is_none());
}

/// Rows without a curve, and many rows: never more than their part.
#[test]
fn pins_without_curves_and_many_rows() {
    let (_parent, mut harness, result) = firmware_run(Some("edges.jsonl"));
    let shown = harness.state().waveform().shown().len();
    for i in 0..shown {
        harness.state_mut().waveform_mut().set_shown(i, false);
    }
    harness.run();
    assert_eq!(row_labels(&harness), ["GPIO2 (led_a)"]);
    assert!(!harness.state().waveform().time_axis_labels().is_empty());
    let many: String = (0..40)
        .map(|n| {
            format!(
                "{{\"endpoint\":\"u1\",\"kind\":\"edge\",\"pin\":\"P{n}\",\"t\":0,\"value\":1}}\n"
            )
        })
        .collect();
    fs::write(result.with_extension("events.jsonl"), many).unwrap();
    harness.state_mut().waveform_mut().open(&result);
    harness.run();
    let panel = harness.state().waveform();
    let area = panel.data_rect().unwrap();
    assert_eq!(panel.pin_rows().len(), 40);
    let top = panel.pin_rows()[0].1.top();
    assert!(top >= area.top() + area.height() * 0.39, "{top} {area:?}");
}

/// Cursor outside the run: no level, as for the curves.
#[test]
fn pins_no_level_outside_the_run() {
    let (_parent, mut harness, _) = firmware_run(Some("edges.jsonl"));
    let view = harness.state_mut().waveform_mut().view_mut().unwrap();
    view.set_cursor(0, Some(4.9e-3));
    view.set_cursor(1, Some(6e-3));
    harness.run();
    let expected = ["low".to_string(), "-".to_string()];
    assert_eq!(
        harness.state().waveform().pin_readout(),
        [("GPIO2 (led_a)".to_string(), expected)]
    );
}

/// A curve that comes without a file (live edit) has no pins of the run
/// shown before.
#[test]
fn pins_go_with_a_live_curve() {
    let (_parent, mut harness, result) = firmware_run(Some("demo.jsonl"));
    let panel = harness.state_mut().waveform_mut();
    let wave = panel.waveform().cloned();
    panel.show_waveform(&result, wave, None);
    harness.run();
    assert!(row_labels(&harness).is_empty());
    assert!(harness.query_by_label(UART_HEADING).is_none());
}
