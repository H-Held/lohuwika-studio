// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! GUI tests of the waveform viewer (studio#008). Uses the helpers of `gui.rs`.

use std::sync::Arc;

use eframe::egui::{self, Modifiers, PointerButton, Pos2, Vec2};
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use lohuwika_studio::{
    App, CURSOR_LABELS, EXPORT_PNG, FIT_ALL, OPEN_RESULT, SaveDialog, WaveformPanel,
};
use studio_core::{NO_DATA, Waveform, format_value};

use super::*;

fn data(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../studio-core/tests/data/results")
        .join(name)
}

/// Project "Runs" with `file` copied into `results/` under `name` as the
/// result of a finished run.
fn after_run(file: &str, name: &str) -> (tempfile::TempDir, Harness<'static, App>, PathBuf) {
    let (parent, mut harness, calls) = run_harness(None);
    harness.get_by_label("rc.cir").click();
    harness.run();
    click(&mut harness, "Run");
    let result = parent.path().join("Runs").join("results").join(name);
    fs::copy(data(file), &result).unwrap();
    calls.lock().unwrap().end = Some(RunEvent::Finished {
        result: result.clone(),
    });
    harness.run();
    (parent, harness, result)
}

fn checked(harness: &Harness<'_, App>, label: &str) -> bool {
    let node = harness.get_by_role_and_label(Role::CheckBox, label);
    node.accesskit_node().toggled() == Some(eframe::egui::accesskit::Toggled::True)
}

fn checkbox_count(harness: &Harness<'_, App>) -> usize {
    harness.query_all_by_role(Role::CheckBox).count()
}

fn set_cursor(harness: &mut Harness<'_, App>, index: usize, text: &str) {
    let field = harness.get_by_role_and_label(Role::TextInput, CURSOR_LABELS[index]);
    field.focus();
    field.type_text(text);
    harness.run();
}

/// C1: after a run the result opens; 4 node voltages on, all columns listed.
#[test]
fn waveform_opens_after_run_four_on() {
    let (_parent, harness, result) = after_run("ladder.csv", "rc-20261214T090000Z.csv");
    let panel = harness.state().waveform();
    assert_eq!(panel.file(), Some(result.as_path()));
    assert_eq!(panel.error(), None);
    harness.get_by_label("Result: rc-20261214T090000Z.csv");
    for name in ["v(in)", "v(n1)", "v(n2)", "v(n3)"] {
        assert!(checked(&harness, name), "{name} on");
    }
    for name in ["v(n4)", "i(v1)"] {
        assert!(!checked(&harness, name), "{name} off");
    }
    assert_eq!(checkbox_count(&harness), 6);
    assert_eq!(panel.shown(), [true, true, true, true, false, false]);
    assert!(panel.plot_rect().is_some());
}

/// C1 via "Open result", and a click on a result in the list.
#[test]
fn waveform_opens_via_open_result_and_list() {
    let parent = tempfile::tempdir().unwrap();
    let (mut harness, calls) = import_harness(parent.path(), vec![data("two.csv")]);
    // Room for the project view above the waveform panel.
    harness.set_size(Vec2::new(1000.0, 1000.0));
    harness.run();
    click(&mut harness, OPEN_RESULT);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(
        harness.state().waveform().file(),
        Some(data("two.csv").as_path())
    );
    let listed = parent.path().join("p").join("results").join("ladder.csv");
    fs::copy(data("ladder.csv"), &listed).unwrap();
    harness.run();
    harness.get_by_label("ladder.csv").click();
    harness.run();
    assert_eq!(harness.state().waveform().file(), Some(listed.as_path()));
    assert_eq!(checkbox_count(&harness), 6);
}

/// "Open result" cancelled: nothing opens.
#[test]
fn waveform_open_result_cancel_changes_nothing() {
    let parent = tempfile::tempdir().unwrap();
    let (mut harness, calls) = import_harness(parent.path(), Vec::new());
    click(&mut harness, OPEN_RESULT);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert!(!harness.state().waveform().is_open());
    assert_eq!(checkbox_count(&harness), 0);
}

/// C10: 2 signals, 2 on, no empty entries.
#[test]
fn waveform_opens_two_signals_no_empty_entries() {
    let (_parent, harness, _) = after_run("two.csv", "two.csv");
    assert!(checked(&harness, "v(a)"));
    assert!(checked(&harness, "v(b)"));
    assert_eq!(checkbox_count(&harness), 2);
}

#[test]
fn waveform_checkbox_turns_signal_off() {
    let (_parent, mut harness, _) = after_run("two.csv", "two.csv");
    harness
        .get_by_role_and_label(Role::CheckBox, "v(a)")
        .click();
    harness.run();
    assert!(!checked(&harness, "v(a)"));
    assert_eq!(harness.state().waveform().shown(), [false, true]);
}

fn x_of(panel: &WaveformPanel, t: f64) -> f32 {
    let rect = panel.data_rect().unwrap();
    panel
        .view()
        .unwrap()
        .x_at(t, f64::from(rect.left()), f64::from(rect.width())) as f32
}

fn drag(harness: &mut Harness<'_, App>, button: PointerButton, from: Pos2, to: Pos2) {
    harness.event(egui::Event::PointerMoved(from));
    harness.event(egui::Event::PointerButton {
        pos: from,
        button,
        pressed: true,
        modifiers: Modifiers::NONE,
    });
    for k in 1..=4 {
        let p = from + (to - from) * (k as f32 / 4.0);
        harness.event(egui::Event::PointerMoved(p));
    }
    harness.event(egui::Event::PointerButton {
        pos: to,
        button,
        pressed: false,
        modifiers: Modifiers::NONE,
    });
    harness.run();
}

/// C2: zoom box 1 to 2 ms with the secondary button, then "Fit all".
#[test]
fn waveform_zoom_box_then_fit_all() {
    let (_parent, mut harness, _) = after_run("ladder.csv", "ladder.csv");
    let panel = harness.state().waveform();
    assert_eq!(panel.view().unwrap().range(), (0.0, 5e-3));
    let y = panel.data_rect().unwrap().center().y;
    let (x1, x2) = (x_of(panel, 1e-3), x_of(panel, 2e-3));
    let pixel = 5e-3 / f64::from(panel.data_rect().unwrap().width());
    drag(
        &mut harness,
        PointerButton::Secondary,
        Pos2::new(x1, y),
        Pos2::new(x2, y),
    );
    let (start, end) = harness.state().waveform().view().unwrap().range();
    assert!((start - 1e-3).abs() <= pixel, "start {start}");
    assert!((end - 2e-3).abs() <= pixel, "end {end}");
    click(&mut harness, FIT_ALL);
    assert_eq!(
        harness.state().waveform().view().unwrap().range(),
        (0.0, 5e-3)
    );
}

/// C11: a zoom box of zero width changes nothing.
#[test]
fn waveform_zoom_box_zero_width_unchanged() {
    let (_parent, mut harness, _) = after_run("ladder.csv", "ladder.csv");
    let rect = harness.state().waveform().data_rect().unwrap();
    let x = rect.center().x;
    drag(
        &mut harness,
        PointerButton::Secondary,
        Pos2::new(x, rect.top() + 10.0),
        Pos2::new(x, rect.bottom() - 10.0),
    );
    assert_eq!(
        harness.state().waveform().view().unwrap().range(),
        (0.0, 5e-3)
    );
}

/// Wheel zooms in around the pointer, drag pans, both stay in the data.
#[test]
fn waveform_wheel_zoom_and_drag_pan() {
    let (_parent, mut harness, _) = after_run("ladder.csv", "ladder.csv");
    let rect = harness.state().waveform().data_rect().unwrap();
    let center = rect.center();
    harness.event(egui::Event::PointerMoved(center));
    harness.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: Vec2::new(0.0, 200.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
        modifiers: Modifiers::NONE,
    });
    harness.run();
    let (start, end) = harness.state().waveform().view().unwrap().range();
    assert!(end - start < 5e-3 * 0.9, "zoomed in: {start}..{end}");
    assert!(start > 0.0 && end < 5e-3);
    drag(
        &mut harness,
        PointerButton::Primary,
        center,
        Pos2::new(rect.right() + 300.0, center.y),
    );
    let (s2, e2) = harness.state().waveform().view().unwrap().range();
    assert_eq!(s2, 0.0, "pan stops at the start");
    assert!((e2 - s2 - (end - start)).abs() < 1e-12, "span kept");
}

fn label_exists(harness: &Harness<'_, App>, text: &str) -> bool {
    harness.query_by_label(text).is_some()
}

/// C3: cursor at a row time shows the CSV value of that row exactly.
#[test]
fn waveform_cursor_at_row_shows_csv_value() {
    let (_parent, mut harness, _) = after_run("ladder.csv", "ladder.csv");
    set_cursor(&mut harness, 0, "0.00100000002");
    harness.get_by_label("t1 = 0.00100000002 s");
    // CSV row: 0.00100000002,0.0999999996,1.24999972e-08,1.37499942e-15,1.437499113e-22,...
    assert!(label_exists(&harness, "0.0999999996 V"));
    let readout = harness.state().waveform().readout();
    let csv = [
        "0.0999999996",
        "1.24999972e-08",
        "1.37499942e-15",
        "1.437499113e-22",
    ];
    assert_eq!(readout.len(), 4);
    for ((name, values), text) in readout.iter().zip(csv) {
        let shown: f64 = values[0].trim_end_matches(" V").parse().unwrap();
        assert_eq!(
            shown.to_bits(),
            text.parse::<f64>().unwrap().to_bits(),
            "{name}"
        );
        assert_eq!(values[1], "-", "no cursor 2");
    }
}

/// C3 by click: the cursor snaps to a sample time; its value is that row's.
#[test]
fn waveform_click_sets_cursor_on_sample() {
    let (_parent, mut harness, _) = after_run("ladder.csv", "ladder.csv");
    let rect = harness.state().waveform().data_rect().unwrap();
    let pos = Pos2::new(rect.left() + rect.width() * 0.37, rect.center().y);
    harness.event(egui::Event::PointerMoved(pos));
    harness.event(egui::Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::NONE,
    });
    harness.event(egui::Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed: false,
        modifiers: Modifiers::NONE,
    });
    harness.run();
    let panel = harness.state().waveform();
    let t = panel.view().unwrap().cursor(0).unwrap();
    let wave = panel.waveform().unwrap();
    let row = wave.time.iter().position(|x| *x == t).expect("sample time");
    assert_eq!(
        panel.readout()[0].1[0],
        format!("{} V", format_value(wave.signals[0].values[row]))
    );
    assert_eq!(panel.view().unwrap().cursor(1), None);
}

/// C12: cursor outside the data shows `-`, no extrapolation.
#[test]
fn waveform_cursor_outside_data_shows_dash() {
    let (_parent, mut harness, _) = after_run("ladder.csv", "ladder.csv");
    set_cursor(&mut harness, 0, "1");
    harness.get_by_label("t1 = 1 s");
    for (_, values) in harness.state().waveform().readout() {
        assert_eq!(values, ["-", "-"]);
    }
}

/// C14: between samples the nearest sample, not interpolated.
#[test]
fn waveform_cursor_between_samples_nearest() {
    let (_parent, mut harness, _) = after_run("two.csv", "two.csv");
    set_cursor(&mut harness, 0, "0.0006");
    set_cursor(&mut harness, 1, "0.0014");
    let readout = harness.state().waveform().readout();
    assert_eq!(
        readout[0],
        (
            "v(a)".to_string(),
            ["0.5 V".to_string(), "0.5 V".to_string()]
        )
    );
    assert_eq!(readout[1].1, ["0.75 V", "0.75 V"]);
}

/// R3: Δt and 1/Δt.
#[test]
fn waveform_cursor_delta_and_frequency() {
    let (_parent, mut harness, _) = after_run("two.csv", "two.csv");
    harness.get_by_label("Δt = -");
    set_cursor(&mut harness, 0, "0.001");
    set_cursor(&mut harness, 1, "0.002");
    harness.get_by_label("Δt = 0.001 s");
    // TC-028-1: was `1/Δt = 1000 Hz`; studio#028 R3 asks for 4 significant
    // digits with SI prefix. A wrong value or format still fails here.
    harness.get_by_label("1/Δt = 1.000 kHz");
    set_cursor(&mut harness, 1, "abc");
    // Not a number: the cursor stays where it was.
    harness.get_by_label("Δt = 0.001 s");
}

/// studio#028 C3: 1/Δt with 4 significant digits and SI prefix.
#[test]
fn waveform_frequency_four_digits() {
    let (_parent, mut harness, _) = after_run("ladder.csv", "ladder.csv");
    set_cursor(&mut harness, 0, "0.0015");
    set_cursor(&mut harness, 1, "0.003");
    harness.get_by_label("Δt = 0.0015 s");
    harness.get_by_label("1/Δt = 666.7 Hz");
    assert!(harness.query_by_label_contains("666.666").is_none());
}

/// studio#028 C4: both cursors at the same time: `-`, never `inf`.
#[test]
fn waveform_frequency_zero_delta_is_dash() {
    let (_parent, mut harness, _) = after_run("ladder.csv", "ladder.csv");
    set_cursor(&mut harness, 0, "0.002");
    set_cursor(&mut harness, 1, "0.002");
    harness.get_by_label("Δt = 0 s");
    harness.get_by_label("1/Δt = -");
    assert!(harness.query_by_label_contains("inf").is_none());
}

/// Ladder result after a run in a 1600 x `height` window, cursors at
/// 1.5 ms and 3 ms (as in `docs/img/waveform.png` of studio#013).
fn big_window(height: f32) -> (tempfile::TempDir, Harness<'static, App>) {
    let (parent, mut harness, _) = after_run("ladder.csv", "ladder.csv");
    harness.set_size(Vec2::new(1600.0, height));
    harness.run();
    set_cursor(&mut harness, 0, "0.0015");
    set_cursor(&mut harness, 1, "0.003");
    (parent, harness)
}

/// Rectangle of the readout row label `name` (the checkbox has the same text).
fn readout_row(harness: &Harness<'_, App>, name: &str) -> egui::Rect {
    harness.get_by_role_and_label(Role::Label, name).rect()
}

fn inside(window: Vec2, rect: egui::Rect) -> bool {
    rect.min.x >= 0.0 && rect.min.y >= 0.0 && rect.max.x <= window.x && rect.max.y <= window.y
}

/// studio#028 C1: 1600 x 1000, 4 signals on: every readout row visible.
#[test]
fn waveform_cursor_table_visible_at_1600x1000() {
    let (_parent, harness) = big_window(1000.0);
    let window = Vec2::new(1600.0, 1000.0);
    assert_eq!(harness.state().waveform().readout().len(), 4);
    for name in ["v(in)", "v(n1)", "v(n2)", "v(n3)"] {
        let rect = readout_row(&harness, name);
        assert!(inside(window, rect), "{name} at {rect:?}");
    }
    harness.get_by_label("1/Δt = 666.7 Hz");
}

/// studio#028 R1 limit: 20 signals on, table taller than the panel: last
/// row below the window first, reachable by scrolling the cursor column.
#[test]
fn waveform_cursor_table_scrolls_when_too_long() {
    let (parent, mut harness, calls) = run_harness(None);
    harness.set_size(Vec2::new(1600.0, 1000.0));
    harness.get_by_label("rc.cir").click();
    harness.run();
    click(&mut harness, "Run");
    let names: Vec<String> = (0..20).map(|i| format!("v(a{i})")).collect();
    let mut csv = format!("time,{}\n", names.join(","));
    for t in 0..3 {
        csv.push_str(&format!("{t},{}\n", vec!["1"; 20].join(",")));
    }
    let result = parent.path().join("Runs").join("results").join("many.csv");
    fs::write(&result, csv).unwrap();
    calls.lock().unwrap().end = Some(RunEvent::Finished { result });
    harness.run();
    for i in 0..20 {
        harness.state_mut().waveform_mut().set_shown(i, true);
    }
    set_cursor(&mut harness, 0, "1");
    let window = Vec2::new(1600.0, 1000.0);
    let before = readout_row(&harness, "v(a19)");
    assert!(
        !inside(window, before),
        "test needs a hidden row: {before:?}"
    );
    harness
        .get_by_role_and_label(Role::Label, "v(a19)")
        .scroll_to_me();
    harness.run();
    let after = readout_row(&harness, "v(a19)");
    assert!(inside(window, after), "after scroll: {after:?}");
}

/// studio#028 C2: the last time axis label lies inside the view.
#[test]
fn waveform_last_time_label_inside_view() {
    let (_parent, harness) = big_window(1000.0);
    let panel = harness.state().waveform();
    let view = panel.plot_rect().unwrap();
    let labels = panel.time_axis_labels();
    let (text, last) = labels.last().unwrap();
    assert_eq!(text, "5.0 ms");
    assert!(view.contains_rect(*last), "{last:?} outside {view:?}");
    for (text, rect) in labels {
        assert!(view.contains_rect(*rect), "{text}: {rect:?}");
    }
}

/// studio#028 R2 limit: labels away from the edges stay centred under
/// their tick; only the outer ones move.
#[test]
fn waveform_inner_time_labels_not_shifted() {
    let (_parent, harness) = big_window(1000.0);
    let panel = harness.state().waveform();
    let labels = panel.time_axis_labels();
    let (text, first) = labels.first().unwrap();
    assert_eq!(text, "0.0 ms");
    assert!(
        (first.center().x - x_of(panel, 0.0)).abs() < 0.5,
        "{first:?}"
    );
    let (text, middle) = &labels[labels.len() / 2];
    assert_eq!(text, "2.5 ms");
    assert!(
        (middle.center().x - x_of(panel, 2.5e-3)).abs() < 0.5,
        "{middle:?}"
    );
    let (_, last) = labels.last().unwrap();
    assert!(last.center().x < x_of(panel, 5e-3), "last label moved left");
}

/// studio#028 C5, C6: the result of a run going is not listed; it is
/// listed when the run has finished.
#[test]
fn result_listed_only_after_run_finished() {
    let (parent, mut harness, calls) = run_harness(None);
    harness.get_by_label("rc.cir").click();
    harness.run();
    click(&mut harness, "Run");
    // The fake runner reserves `fake.csv`; the real one creates it at start.
    let result = parent.path().join("Runs").join("results").join("fake.csv");
    fs::copy(data("two.csv"), &result).unwrap();
    harness.run();
    harness.get_by_label("Running: rc.cir");
    assert!(harness.query_by_label("fake.csv").is_none());
    calls.lock().unwrap().end = Some(RunEvent::Finished {
        result: result.clone(),
    });
    harness.run();
    harness.get_by_label("Finished: fake.csv");
    harness.get_by_label("fake.csv");
}

/// studio#028 C6: a stopped run lists its partial result, as before.
#[test]
fn result_listed_after_stop() {
    let (parent, mut harness, _calls) = run_harness(None);
    harness.get_by_label("rc.cir").click();
    harness.run();
    click(&mut harness, "Run");
    let result = parent.path().join("Runs").join("results").join("fake.csv");
    fs::write(&result, "time,v(a)\n0,1\n").unwrap();
    harness.run();
    assert!(harness.query_by_label("fake.csv").is_none());
    click(&mut harness, "Stop");
    harness.get_by_label("Stopped");
    harness.get_by_label("fake.csv");
}

fn open_file(file: &str) -> (tempfile::TempDir, Harness<'static, App>) {
    let parent = tempfile::tempdir().unwrap();
    let (mut harness, _) = import_harness(parent.path(), vec![data(file)]);
    click(&mut harness, OPEN_RESULT);
    (parent, harness)
}

/// C6: no header: STU070, view empty, project view unaffected, no panic.
#[test]
fn waveform_without_header_shows_stu070() {
    let (_parent, harness) = open_file("no-header.csv");
    harness.get_by_label(&format!(
        "error STU070: result {} cannot be read: header missing",
        data("no-header.csv").display()
    ));
    assert_eq!(checkbox_count(&harness), 0);
    assert!(harness.state().waveform().plot_rect().is_none());
    harness.get_by_label("Cases");
    harness.get_by_label(NO_DATA);
}

/// C7: `abc` in line 50: STU071, rows before stay shown.
#[test]
fn waveform_not_a_number_keeps_rows() {
    let (_parent, harness) = open_file("bad-line50.csv");
    harness.get_by_label(&format!(
        "error STU071: result {} line 50: not a number 'abc'",
        data("bad-line50.csv").display()
    ));
    let panel = harness.state().waveform();
    assert_eq!(panel.waveform().unwrap().len(), 48);
    assert_eq!(checkbox_count(&harness), 2);
    assert!(panel.plot_rect().is_some());
}

/// C8: header only: `no data in result`.
#[test]
fn waveform_header_only_shows_no_data() {
    let (_parent, harness) = open_file("header-only.csv");
    harness.get_by_label("no data in result");
    assert_eq!(harness.state().waveform().error(), None);
    assert_eq!(checkbox_count(&harness), 0);
}

struct FixedSave(Option<PathBuf>);

impl SaveDialog for FixedSave {
    fn save_file(&mut self, _title: &str, _folder: Option<&Path>, _name: &str) -> Option<PathBuf> {
        self.0.clone()
    }
}

/// Click "Export PNG" and answer the screenshot request with a plain image
/// of the whole window, as eframe does.
fn export(harness: &mut Harness<'_, App>, target: Option<PathBuf>) -> bool {
    harness
        .state_mut()
        .waveform_mut()
        .set_save_dialog(Box::new(FixedSave(target)));
    harness
        .get_by_role_and_label(Role::Button, EXPORT_PNG)
        .click();
    harness.step();
    let callbacks: Vec<egui::ScreenshotCallback> = harness
        .output()
        .viewport_output
        .values()
        .flat_map(|v| v.commands.iter())
        .filter_map(|c| match c {
            egui::ViewportCommand::Screenshot(callback) => Some(callback.clone()),
            _ => None,
        })
        .collect();
    let found = !callbacks.is_empty();
    let ppp = harness.ctx.pixels_per_point();
    let size = harness.ctx.content_rect().size() * ppp;
    let image = Arc::new(egui::ColorImage::filled(
        [size.x as usize, size.y as usize],
        egui::Color32::from_rgb(10, 20, 30),
    ));
    for callback in callbacks {
        callback.complete(Arc::clone(&image));
    }
    harness.run();
    found
}

fn png_size(path: &Path) -> (u32, u32) {
    let bytes = fs::read(path).unwrap();
    assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n");
    (
        u32::from_be_bytes(bytes[16..20].try_into().unwrap()),
        u32::from_be_bytes(bytes[20..24].try_into().unwrap()),
    )
}

/// C5: export PNG: file exists, size equals the view size.
#[test]
fn waveform_export_png_has_view_size() {
    let (parent, mut harness, _) = after_run("ladder.csv", "ladder.csv");
    let target = parent.path().join("view.png");
    // The view as it is when "Export PNG" is clicked.
    let rect = harness.state().waveform().plot_rect().unwrap();
    assert!(export(&mut harness, Some(target.clone())));
    let ppp = harness.ctx.pixels_per_point();
    assert_eq!(
        png_size(&target),
        (
            (rect.width() * ppp).round() as u32,
            (rect.height() * ppp).round() as u32
        )
    );
    assert_eq!(harness.state().waveform().export_error(), None);
    harness.get_by_label(&format!("Exported {}", target.display()));
}

/// C15: export to a path that cannot be written: STU072.
#[test]
fn waveform_export_unwritable_shows_stu072() {
    let (parent, mut harness, _) = after_run("ladder.csv", "ladder.csv");
    let target = parent.path().join("no-folder").join("view.png");
    let reason = fs::File::create(&target).unwrap_err().to_string();
    assert!(export(&mut harness, Some(target.clone())));
    harness.get_by_label(&format!(
        "error STU072: cannot write {}: {reason}",
        target.display()
    ));
    assert!(!target.exists());
}

/// Export cancelled in the dialog: no screenshot, no file.
#[test]
fn waveform_export_cancel_does_nothing() {
    let (_parent, mut harness, _) = after_run("ladder.csv", "ladder.csv");
    assert!(!export(&mut harness, None));
    assert_eq!(harness.state().waveform().export_error(), None);
}

/// Closing the project closes the result.
#[test]
fn waveform_closes_with_project() {
    let (_parent, mut harness, _) = after_run("two.csv", "two.csv");
    assert!(harness.state().waveform().is_open());
    harness.get_by_label("File").click();
    harness.run();
    click(&mut harness, "Close project");
    assert!(!harness.state().waveform().is_open());
    assert_eq!(checkbox_count(&harness), 0);
}

/// C4 (R4): 20 signals of 1e6 points, all on, 1920 x 1080. Runs 50
/// frames, each with a different range, so nothing can be reused. Per
/// frame: `now()` before, then frame and tessellation (no GPU), then
/// `now()` after. Returns the 50 differences.
fn redraw_times(mut now: impl FnMut() -> std::time::Duration) -> Vec<std::time::Duration> {
    let n = 1_000_000;
    let time: Vec<f64> = (0..n).map(|i| i as f64 * 1e-9).collect();
    let signals = (0..20)
        .map(|s| {
            let values = (0..n)
                .map(|i| ((i as f64) * 1e-4 * (s + 1) as f64).sin() + s as f64)
                .collect();
            (format!("v(n{s})"), values)
        })
        .collect();
    let wave = Waveform::new("time", time, signals);
    let mut panel = WaveformPanel::default();
    panel.show_waveform(Path::new("big.csv"), Some(wave), None);
    for s in 0..20 {
        panel.set_shown(s, true);
    }
    let mut harness = Harness::builder()
        .with_size(Vec2::new(1920.0, 1080.0))
        .build_ui_state(|ui, panel: &mut WaveformPanel| panel.show(ui), panel);
    harness.run();
    let mut times = Vec::new();
    for frame in 0..50 {
        if let Some(view) = harness.state_mut().view_mut() {
            if frame % 2 == 0 {
                view.fit_all();
            } else {
                view.zoom_at(5e-4, 0.5);
            }
        }
        let start = now();
        harness.step();
        let shapes = harness.output().shapes.clone();
        let ppp = harness.ctx.pixels_per_point();
        let meshes = harness.ctx.tessellate(shapes, ppp);
        times.push(now() - start);
        assert!(!meshes.is_empty());
    }
    times.sort();
    times
}

fn median(times: &[std::time::Duration]) -> std::time::Duration {
    times[times.len() / 2]
}

mod speed_medium {
    use std::time::Duration;

    use cpu_time::ThreadTime;

    use super::*;

    /// C4 (R4): redraw under 16 ms, median of 50 frames. Clock: CPU time
    /// of this thread (studio#029, TC-029-1; decision
    /// `decisions/closed/2026-12-14-029-redraw-timing.md`). Wall time
    /// failed under load (18 to 39.6 ms at load average 13 to 42; alone
    /// 5.9 to 13.4 ms). Wall time: `speed_slow::waveform_redraw_wall_time`.
    ///
    /// Drawing is single-threaded today: no rayon, no `thread::spawn` in
    /// the waveform code (checked 2026-12-14), egui tessellates on the
    /// calling thread. If drawing gets worker threads, add their CPU time
    /// here, or the test misses slower code. CPU time of the whole process
    /// is no option: `cargo test` runs other tests in the same process.
    ///
    /// Per OS (crate `cpu-time`): Linux and macOS
    /// `clock_gettime(CLOCK_THREAD_CPUTIME_ID)`, ns resolution. Windows
    /// `GetThreadTimes`: counts in clock ticks (about 15.6 ms), so one
    /// frame reads 0 or 1 tick and the median says nothing. There the
    /// mean of the 50 frames is checked as well (tick errors average out, under 1 ms).
    #[test]
    fn waveform_redraw_20_signals_1e6_points() {
        let times = redraw_times(|| ThreadTime::now().as_duration());
        let median = median(&times);
        let mean = times.iter().sum::<Duration>() / times.len() as u32;
        println!(
            "waveform redraw CPU time median {median:?}, mean {mean:?}, max {:?}",
            times[times.len() - 1]
        );
        assert!(median < Duration::from_millis(16), "median {median:?}");
        if cfg!(windows) {
            assert!(mean < Duration::from_millis(16), "mean {mean:?}");
        }
    }
}

mod speed_slow {
    use std::time::{Duration, Instant};

    use super::*;

    /// C4 (R4) as the user feels it: wall time, limit 16 ms, median of 50
    /// frames (studio#029 R2). Fails when other work shares the CPU: run
    /// alone, see docs/TESTING.md. Class `speed_slow` by Henry's decision
    /// (`decisions/closed/2026-12-14-029-redraw-timing.md`), not by
    /// duration.
    #[test]
    fn waveform_redraw_wall_time() {
        let base = Instant::now();
        let times = redraw_times(|| base.elapsed());
        let median = median(&times);
        println!(
            "waveform redraw wall time median {median:?}, max {:?}",
            times[times.len() - 1]
        );
        assert!(median < Duration::from_millis(16), "median {median:?}");
    }
}
