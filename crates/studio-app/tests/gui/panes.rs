// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! studio#039: pane modes and the `NO_SIGNAL` text of the waveform panel
//! (studio#008). Both are only painted, so the tests read the shapes of the
//! last frame. Uses the helpers of `gui.rs`.

use eframe::egui::epaint::{RectShape, Shape, TextShape};
use lohuwika_studio::{NO_SIGNAL, PaneMode};

use super::*;

/// Project "Runs" with `ladder.csv` as the result of a finished run:
/// v(in), v(n1) to v(n3) on (unit V), v(n4) and i(v1) off.
fn ladder() -> (tempfile::TempDir, Harness<'static, App>) {
    let (parent, mut harness, calls) = run_harness(None);
    harness.set_size(eframe::egui::Vec2::new(1600.0, 1000.0));
    harness.get_by_label("rc.cir").click();
    harness.run();
    click(&mut harness, "Run");
    let result = parent
        .path()
        .join("Runs")
        .join("results")
        .join("rc-20261226T040000Z.csv");
    let source =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../studio-core/tests/data/results/ladder.csv");
    fs::copy(source, &result).unwrap();
    calls.lock().unwrap().end = Some(RunEvent::Finished { result });
    harness.run();
    assert_eq!(
        harness.state().waveform().shown(),
        [true, true, true, true, false, false]
    );
    (parent, harness)
}

/// All shapes of the last frame, nested ones too.
fn shapes(harness: &Harness<'_, App>) -> Vec<Shape> {
    fn flat(shape: &Shape, out: &mut Vec<Shape>) {
        if let Shape::Vec(inner) = shape {
            for s in inner {
                flat(s, out);
            }
        } else {
            out.push(shape.clone());
        }
    }
    let mut out = Vec::new();
    for clipped in &harness.output().shapes {
        flat(&clipped.shape, &mut out);
    }
    out
}

/// Pane backgrounds: rectangles in the pane colour as wide as the data area.
fn panes(harness: &Harness<'_, App>) -> usize {
    let data = harness.state().waveform().data_rect().unwrap();
    let fill = harness.ctx.global_style().visuals.extreme_bg_color;
    shapes(harness)
        .iter()
        .filter(|s| {
            matches!(s, Shape::Rect(RectShape { rect, fill: f, .. })
                if *f == fill && rect.left() == data.left() && rect.width() == data.width())
        })
        .count()
}

/// Painted texts of the last frame.
fn texts(harness: &Harness<'_, App>) -> Vec<String> {
    shapes(harness)
        .iter()
        .filter_map(|s| match s {
            Shape::Text(TextShape { galley, .. }) => Some(galley.text().to_string()),
            _ => None,
        })
        .collect()
}

/// Chooses `mode` in the "Panes" box.
fn choose(harness: &mut Harness<'_, App>, mode: PaneMode) {
    harness
        .get_by_role_and_label(Role::ComboBox, "Panes")
        .click();
    harness.run();
    harness.get_by_label(mode.label()).click();
    harness.run();
    assert!(
        harness.query_by_label(mode.label()).is_none(),
        "popup closed"
    );
}

/// C1: pane per signal: one pane per shown signal (4, then 5 with i(v1)).
#[test]
fn pane_per_signal_one_pane_each() {
    let (_parent, mut harness) = ladder();
    choose(&mut harness, PaneMode::PerSignal);
    assert_eq!(panes(&harness), 4);
    harness.state_mut().waveform_mut().set_shown(5, true);
    harness.run();
    assert_eq!(panes(&harness), 5);
    let names = texts(&harness);
    for name in ["v(in)", "v(n1)", "v(n2)", "v(n3)", "i(v1)"] {
        assert!(names.iter().any(|t| t == name), "{name} not painted");
    }
}

/// C2: one pane: all shown signals, also of two units, in one pane. The
/// default (pane per unit) gives two panes for V and A.
#[test]
fn one_pane_for_all_signals() {
    let (_parent, mut harness) = ladder();
    harness.state_mut().waveform_mut().set_shown(5, true);
    harness.run();
    assert_eq!(panes(&harness), 2, "pane per unit: V and A");
    choose(&mut harness, PaneMode::Single);
    assert_eq!(panes(&harness), 1);
    choose(&mut harness, PaneMode::PerSignal);
    assert_eq!(panes(&harness), 5);
    choose(&mut harness, PaneMode::Single);
    assert_eq!(panes(&harness), 1);
}

/// C3: every signal off: no pane, the `NO_SIGNAL` text instead, in every
/// mode. With a signal on the text is not painted.
#[test]
fn no_signal_text_when_all_off() {
    let (_parent, mut harness) = ladder();
    assert!(!texts(&harness).iter().any(|t| t == NO_SIGNAL));
    for i in 0..6 {
        harness.state_mut().waveform_mut().set_shown(i, false);
    }
    harness.run();
    for mode in [PaneMode::PerSignal, PaneMode::Single, PaneMode::PerUnit] {
        choose(&mut harness, mode);
        assert_eq!(panes(&harness), 0, "{mode:?}");
        assert!(
            texts(&harness).iter().any(|t| t == NO_SIGNAL),
            "{mode:?}: no {NO_SIGNAL:?}"
        );
    }
    harness.state_mut().waveform_mut().set_shown(1, true);
    harness.run();
    assert_eq!(panes(&harness), 1);
    assert!(!texts(&harness).iter().any(|t| t == NO_SIGNAL));
}
