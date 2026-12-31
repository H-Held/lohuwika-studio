// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Pin events of a firmware run (studio#010): digital rows and UART lines.

// Whole file is test code: helpers may unwrap like the tests (clippy.toml allow-*-in-tests).
#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};

use studio_core::{
    DigitalTrace, LoadedEvents, PinMap, PinRow, UART_LINE_MAX, UartDirection, parse_events,
    read_events,
};

fn data(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data/events")
        .join(name)
}

fn map() -> PinMap {
    PinMap::parse(&fs::read_to_string(data("cosim.toml")).unwrap())
}

fn load(name: &str) -> LoadedEvents {
    let path = data(name);
    parse_events(&path, &fs::read(&path).unwrap(), &map())
}

fn parse(text: &str) -> LoadedEvents {
    parse_events(Path::new("e.jsonl"), text.as_bytes(), &map())
}

/// Rows of a file without error.
fn rows(name: &str) -> Vec<PinRow> {
    let loaded = load(name);
    assert_eq!(loaded.error, None);
    loaded.events.rows
}

fn labels(rows: &[PinRow]) -> Vec<&str> {
    rows.iter().map(|r| r.label.as_str()).collect()
}

/// Compares edges; times to a hundredth of a picosecond.
fn assert_edges(row: &PinRow, range: (f64, f64), expected: &[(f64, bool)]) {
    let edges = row.edges(range.0, range.1, 1000);
    assert_eq!(edges.len(), expected.len(), "{edges:?}");
    for (got, want) in edges.iter().zip(expected) {
        assert!((got.0 - want.0).abs() < 1e-14, "{got:?} {want:?}");
        assert_eq!(got.1, want.1, "{got:?}");
    }
}

fn pwm(t: f64, pin: &str, value: &str) -> String {
    format!(r#"{{"endpoint":"u1","kind":"pwm","pin":"{pin}","t":{t},"value":{{{value}}}}}"#)
}

/// C1: 20 edges, one row, the times of the file.
#[test]
fn twenty_edges_one_row() {
    let rows = rows("edges.jsonl");
    assert_eq!(labels(&rows), ["GPIO2 (led_a)"]);
    let expected: Vec<(f64, bool)> = (1..=20)
        .map(|k| (f64::from(k) * 2e-4, k % 2 == 1))
        .collect();
    assert_edges(&rows[0], (0.0, 5e-3), &expected);
    // Before the first event: low.
    assert!(!rows[0].level_at(1e-4));
    assert!(rows[0].level_at(2e-4));
}

/// C2, C3, C8: text, hex, bytes that cannot be shown, time of the first byte.
#[test]
fn uart_lines_text_and_hex() {
    let events = load("demo.jsonl").events;
    let lines: Vec<(f64, &str, String)> = events
        .lines
        .iter()
        .map(|l| (l.t, events.sources[l.source].label.as_str(), l.text()))
        .collect();
    assert_eq!(
        lines,
        [
            (0.0011, "GPIO43 (tx)", "tick 0".to_string()),
            (0.0015, "GPIO44 (rx)", "go\\x07".to_string()),
            (0.0021, "GPIO43 (tx)", "tick \\xFF1".to_string()),
        ]
    );
    assert_eq!(events.lines[0].hex(), "74 69 63 6B 20 30 0D 0A");
    assert_eq!(events.lines[1].hex(), "67 6F 07 0A");
    let directions: Vec<_> = events
        .lines
        .iter()
        .map(|l| events.sources[l.source].direction)
        .collect();
    assert_eq!(
        directions,
        [
            Some(UartDirection::Sent),
            Some(UartDirection::Received),
            Some(UartDirection::Sent)
        ]
    );
}

/// Two pins that send at the same time do not mix; text of several bytes
/// per character stays text; a line without line feed ends at the limit.
#[test]
fn uart_pins_do_not_mix_and_long_lines_end() {
    let uart = |pin: &str, t: f64, bytes: &[u8]| {
        format!(r#"{{"endpoint":"u1","kind":"uart","pin":"{pin}","t":{t},"value":{bytes:?}}}"#)
    };
    let text = [
        uart("GPIO43", 0.1, "22 °".as_bytes()),
        uart("GPIO44", 0.2, b"a\n"),
        uart("GPIO43", 0.3, b"C\n"),
        uart("GPIO44", 0.4, &[b'x'; UART_LINE_MAX + 1]),
    ]
    .join("\n");
    let events = parse(&text).events;
    let lines: Vec<(f64, usize, usize)> = events
        .lines
        .iter()
        .map(|l| (l.t, l.source, l.bytes.len()))
        .collect();
    assert_eq!(
        lines,
        [
            (0.1, 0, 7),
            (0.2, 1, 2),
            (0.4, 1, UART_LINE_MAX),
            (0.4, 1, 1)
        ]
    );
    assert_eq!(events.lines[0].text(), "22 °C");
    assert!(events.rows.is_empty(), "UART alone gives no level");
}

/// C5, C10: names of the pin map, `(no net)` else; several endpoints.
#[test]
fn pin_names() {
    let rows = rows("demo.jsonl");
    assert_eq!(labels(&rows), ["GPIO2 (led_a)", "GPIO9 (no net)"]);
    let two = parse(
        r#"{"endpoint":"u2","kind":"edge","pin":"GPIO2","t":0,"value":1}
{"endpoint":"u1","kind":"edge","pin":"GPIO2","t":0,"value":1}"#,
    );
    assert_eq!(
        labels(&two.events.rows),
        ["u1.GPIO2 (led_a)", "u2.GPIO2 (no net)"]
    );
    // A pin map that is no TOML: names without nets.
    let path = data("edges.jsonl");
    let loaded = parse_events(&path, &fs::read(&path).unwrap(), &PinMap::parse("[[x"));
    assert_eq!(labels(&loaded.events.rows), ["GPIO2 (no net)"]);
}

/// C6: a firmware run without events file; a run without firmware has none.
#[test]
fn missing_events_file() {
    let dir = tempfile::tempdir().unwrap();
    let result = dir.path().join("a.csv");
    assert_eq!(read_events(&result), None);
    fs::copy(data("cosim.toml"), dir.path().join("a.cosim.toml")).unwrap();
    let error = read_events(&result).unwrap().error.unwrap();
    assert_eq!(error.code(), "STU090");
    let path = dir.path().join("a.events.jsonl");
    assert_eq!(
        error.to_string(),
        format!(
            "no pin events for this run (file {} missing)",
            path.display()
        )
    );
    // A folder in place of the file.
    fs::create_dir(&path).unwrap();
    let error = read_events(&result).unwrap().error.unwrap();
    assert_eq!(error.code(), "STU092");
    assert!(
        error
            .to_string()
            .starts_with(&format!("events {} cannot be read: ", path.display())),
        "{error}"
    );
}

/// The files next to the result are found; the labels come from its map.
#[test]
fn reads_files_next_to_the_result() {
    let dir = tempfile::tempdir().unwrap();
    fs::copy(data("cosim.toml"), dir.path().join("a.cosim.toml")).unwrap();
    fs::copy(data("demo.jsonl"), dir.path().join("a.events.jsonl")).unwrap();
    let loaded = read_events(&dir.path().join("a.csv")).unwrap();
    assert_eq!(loaded, load("demo.jsonl"));
}

/// C7: line 7 is no JSON; lines 1 to 6 stay.
#[test]
fn bad_line_keeps_the_lines_before() {
    let loaded = load("bad-line-7.jsonl");
    let error = loaded.error.unwrap();
    assert_eq!(error.code(), "STU091");
    let path = data("bad-line-7.jsonl");
    assert_eq!(
        error.to_string(),
        format!("events {} line 7: not JSON (column 17)", path.display())
    );
    assert_eq!(loaded.events.rows[0].edges(0.0, 1.0, 100).len(), 6);
}

/// Every reason of `STU091`.
#[test]
fn bad_line_reasons() {
    let good = r#""channel":"c","period_ps":10,"high_ps":5,"polarity":"high""#;
    let event = |kind: &str, value: &str| {
        format!(r#"{{"endpoint":"u1","kind":"{kind}","pin":"A","t":0,"value":{value}}}"#)
    };
    let cases = [
        (
            r#"{"endpoint":"u1","kind":"edge","t":0,"value":1}"#.to_string(),
            "'pin' is missing or not a text",
        ),
        (
            r#"{"endpoint":"u1","kind":"edge","pin":"A","value":1}"#.to_string(),
            "'t' is missing or not a time",
        ),
        (
            r#"{"endpoint":"u1","kind":"edge","pin":"A","t":-1,"value":1}"#.to_string(),
            "'t' is missing or not a time",
        ),
        (event("dance", "1"), "unknown kind 'dance'"),
        (event("edge", "2"), "wrong value of 'edge'"),
        (event("uart", "[256]"), "wrong value of 'uart'"),
        (
            event("pulses", r#"{"idle":0,"items":[[1]]}"#),
            "wrong value of 'pulses'",
        ),
        (
            event("pulses", r#"{"items":[]}"#),
            "wrong value of 'pulses'",
        ),
        (
            pwm(0.0, "A", &good.replace("10", "4")),
            "wrong value of 'pwm'",
        ),
        (
            pwm(
                0.0,
                "A",
                &good.replace("10,\"high_ps\":5", "0,\"high_ps\":0"),
            ),
            "wrong value of 'pwm'",
        ),
        (
            pwm(0.0, "A", &good.replace("10", "18446744073709551615")),
            "wrong value of 'pwm'",
        ),
        (
            pwm(0.0, "A", &good.replace("\"high\"", "\"up\"")),
            "wrong value of 'pwm'",
        ),
        (
            pwm(0.0, "A", &format!("{good},\"dead_ps\":11")),
            "wrong value of 'pwm'",
        ),
        (
            pwm(0.0, "A", &format!("{good},\"pin_n\":3")),
            "wrong value of 'pwm'",
        ),
    ];
    for (line, reason) in cases {
        let loaded = parse(&line);
        let text = loaded.error.map(|e| e.to_string());
        assert_eq!(
            text,
            Some(format!("events e.jsonl line 1: {reason}")),
            "{line}"
        );
        assert!(loaded.events.rows.is_empty(), "{line}");
    }
    assert_eq!(parse(&pwm(0.0, "A", good)).error, None);
}

/// C11: a `pwm` runs until the next event of the pin.
#[test]
fn pwm_until_the_next_event() {
    let rows = rows("pwm.jsonl");
    let expected: Vec<(f64, bool)> = [1e-3, 2e-3, 3e-3]
        .iter()
        .flat_map(|t| [(*t, true), (*t + 2.5e-4, false)])
        .collect();
    assert_edges(&rows[0], (0.0, 5e-3), &expected);
    assert!(!rows[0].level_at(4.1e-3));
}

/// `polarity` `low`: active level low.
#[test]
fn pwm_active_low_is_inverted() {
    let value = r#""channel":"c","period_ps":1000000000,"high_ps":250000000,"polarity":"low""#;
    let rows = parse(&pwm(1e-3, "GPIO2", value)).events.rows;
    // Low before the first event and in the first active part.
    assert_edges(
        &rows[0],
        (0.0, 2.5e-3),
        &[(1.25e-3, true), (2e-3, false), (2.25e-3, true)],
    );
    let full = value.replace("250000000", "1000000000");
    let rows = parse(&pwm(1e-3, "GPIO2", &full)).events.rows;
    assert_edges(&rows[0], (0.0, 1.0), &[]);
}

/// C12: the pulses once, then idle; a later event cuts them.
#[test]
fn pulses_once_then_idle() {
    let first = rows("pulses.jsonl");
    let expected = [
        (2e-3, true),
        (2.001e-3, false),
        (2.003e-3, true),
        (2.004e-3, false),
    ];
    assert_edges(&first[0], (0.0, 5e-3), &expected);
    let text = fs::read_to_string(data("pulses.jsonl")).unwrap()
        + r#"{"endpoint":"u1","kind":"edge","pin":"GPIO2","t":0.0020005,"value":0}"#;
    let cut = parse(&text).events.rows;
    assert_edges(&cut[0], (0.0, 5e-3), &[(2e-3, true), (2.0005e-3, false)]);
}

/// C13: no active time is constant; `power` gives no row and no error.
#[test]
fn pwm_zero_and_power() {
    let rows = rows("pwm-zero.jsonl");
    assert_eq!(labels(&rows), ["GPIO2 (led_a)"]);
    assert_edges(&rows[0], (0.0, 1.0), &[]);
    assert!(!rows[0].level_at(1.5e-3));
}

/// C14: the pair with dead time, never both high.
#[test]
fn half_bridge_with_dead_time() {
    let rows = rows("half-bridge.jsonl");
    assert_eq!(labels(&rows), ["GPIO2 (led_a)", "GPIO3 (led_n)"]);
    assert_edges(
        &rows[0],
        (0.0, 1.9e-3),
        &[(1.001e-3, true), (1.25e-3, false)],
    );
    assert_edges(&rows[1], (0.0, 2e-3), &[(1.251e-3, true), (2e-3, false)]);
    for k in 0..40_000 {
        let t = f64::from(k) * 1.1e-7;
        assert!(!(rows[0].level_at(t) && rows[1].level_at(t)), "{t}");
    }
}

/// C15: without `pin_n` no second row.
#[test]
fn pwm_without_second_pin() {
    let text = fs::read_to_string(data("half-bridge.jsonl"))
        .unwrap()
        .replace(r#","pin_n":"GPIO3""#, "");
    let loaded = parse(&text);
    assert_eq!(loaded.error, None);
    assert_eq!(labels(&loaded.events.rows), ["GPIO2 (led_a)"]);
}

/// Dead time as long as the active time, and 0 % and 100 % of a pair.
#[test]
fn half_bridge_limits() {
    let levels = |high: u64, dead: u64| {
        let value = format!(
            r#""channel":"c","period_ps":1000,"high_ps":{high},"dead_ps":{dead},"pin_n":"GPIO3","polarity":"high""#
        );
        let rows = parse(&pwm(0.0, "GPIO2", &value)).events.rows;
        let times: Vec<f64> = (0..1000).map(|ps| f64::from(ps) * 1e-12).collect();
        [0, 1].map(|r: usize| times.iter().filter(|t| rows[r].level_at(**t)).count())
    };
    assert_eq!(levels(0, 100), [0, 1000]);
    assert_eq!(levels(1000, 100), [1000, 0]);
    assert_eq!(levels(100, 100), [0, 800]);
    assert_eq!(levels(950, 100), [850, 0]);
    assert_eq!(levels(400, 100), [300, 500]);
}

/// A UART frame ends a pattern; the line is high after it.
#[test]
fn uart_ends_a_pwm() {
    let text = fs::read_to_string(data("half-bridge.jsonl")).unwrap()
        + r#"{"endpoint":"u1","kind":"uart","pin":"GPIO2","t":0.0015,"value":[65]}"#;
    let rows = parse(&text).events.rows;
    assert_edges(
        &rows[0],
        (0.0, 1.0),
        &[(1.001e-3, true), (1.25e-3, false), (1.5e-3, true)],
    );
}

/// Fast signal over a long time: one level pair per column at once; zoomed
/// in, the edges are there again. No edge list: 1e10 edges in the run.
#[test]
fn long_pwm_is_drawn_by_column() {
    let value = r#""channel":"c","period_ps":200000,"high_ps":100000,"polarity":"high""#;
    let text = format!(
        "{}\n{}",
        pwm(500.0, "GPIO2", value),
        r#"{"endpoint":"u1","kind":"edge","pin":"GPIO2","t":750,"value":1}"#
    );
    let row = parse(&text).events.rows.remove(0);
    let DigitalTrace::Columns(columns) = row.trace(0.0, 1000.0, 100) else {
        panic!("edges");
    };
    assert_eq!(columns.len(), 100);
    assert_eq!(columns[49], (true, false));
    assert!(columns[50..75].iter().all(|c| *c == (true, true)));
    assert_eq!(columns[75], (false, true));
    let DigitalTrace::Edges(level, edges) = row.trace(600.0, 600.000_001, 100) else {
        panic!("columns");
    };
    assert!(level);
    assert_eq!(edges.len(), 10);
}
