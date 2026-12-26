// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Pictures for `docs/img` (studio#013): the real app in an `egui_kittest`
//! harness, drawn by the software renderer (`SoftwareRenderer`, no GPU).
//! Fixed size, light theme, built-in fonts, fixed file names: same inputs
//! give the same pictures.
//!
//! `screenshots <result.csv> <out dir> [<width>x<height>]`
//!
//! `<result.csv>`: `lohuwika run` result of `buck-12v-to-5v.cir` (next to this
//! file). Run by `scripts/screenshots.sh`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::{Arc, Mutex};

use eframe::egui::{self, TexturesDelta, Vec2, accesskit::Role};
use egui_kittest::kittest::Queryable as _;
use egui_kittest::{Harness, TestRenderer};
use lohuwika_studio::{
    App, CURSOR_LABELS, NAME_LABEL, SoftwareRenderer, TITLE, image_bytes, print_error,
};
use studio_core::{
    CoreCount, Error, FolderDialog, RunEvent, RunHandle, RunRequest, Runner, write_png,
};

/// Netlist of the case: LoHuWiKa `examples/buck-12v-to-5v/circuit.cir` (LoHuWiKa#059).
const NETLIST: &str = include_str!("buck-12v-to-5v.cir");
const CASE_FILE: &str = "buck-12v-to-5v.cir";
/// Fixed result name: a real run would put the start time here.
const RESULT_FILE: &str = "buck-12v-to-5v-20261214T120000Z.csv";
const PROJECT: &str = "Buck converter";
/// Shown project folder; relative, so no local path gets into a picture.
const PARENT: &str = "projects";
const SIZE: [u32; 2] = [1600, 1000];
const SOCIAL_SIZE: [u32; 2] = [1280, 640];
/// Cursors in the ringing after start-up. Δt = 4 ms exactly in binary
/// floating point too, so the readout shows short numbers.
const CURSORS: [&str; 2] = ["1e-3", "5e-3"];
/// Signals shown, in result column order (without `time`): `v(out)` and
/// `i(l1)`, so the picture shows two panes (V and A).
const SHOWN: [bool; 7] = [false, false, false, true, false, false, true];

/// Fixed 8 cores, so the core slider label is the same on every machine
/// (studio#006).
struct EightCores;

impl CoreCount for EightCores {
    fn cores(&self) -> Option<std::num::NonZeroUsize> {
        std::num::NonZeroUsize::new(8)
    }
}

struct FixedDialog;

impl FolderDialog for FixedDialog {
    fn pick_folder(&mut self, _title: &str) -> Option<PathBuf> {
        Some(PathBuf::from(PARENT))
    }
}

/// Plays back the given result: "Run" ends at once with a copy of it.
struct ReplayRunner {
    source: PathBuf,
    last: RunEvent,
}

impl Runner for ReplayRunner {
    fn start(&mut self, request: RunRequest) -> Result<RunHandle, Error> {
        let result = request.results_dir.join(RESULT_FILE);
        // A failed copy shows as a waveform error; `main` checks for it.
        let _ = fs::copy(&self.source, &result);
        self.last = RunEvent::Finished {
            result: result.clone(),
        };
        Ok(RunHandle {
            case: request.case,
            result,
        })
    }

    fn stop(&mut self) {}

    fn poll(&mut self) -> RunEvent {
        self.last.clone()
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            print_error(&format!("screenshot: {message}"));
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[String]) -> Result<(), String> {
    let (Some(result), Some(out)) = (args.first(), args.get(1)) else {
        return Err("usage: screenshots <result.csv> <out dir> [<width>x<height>]".to_string());
    };
    let size = args.get(2).map_or(Ok(SIZE), |text| parse_size(text))?;
    let result = Path::new(result);
    if !result.is_file() {
        return Err(format!(
            "run the buck example first ({} missing)",
            result.display()
        ));
    }
    let result = absolute(result)?;
    let out = absolute(Path::new(out))?;
    fs::create_dir_all(&out).map_err(|e| format!("cannot create {}: {e}", out.display()))?;
    let work = out.join("work");
    // Always a fresh project: the pictures must not depend on an old run.
    if work.exists() {
        fs::remove_dir_all(&work).map_err(|e| format!("cannot remove {}: {e}", work.display()))?;
    }
    fs::create_dir_all(work.join(PARENT))
        .map_err(|e| format!("cannot create {}: {e}", work.display()))?;
    std::env::set_current_dir(&work)
        .map_err(|e| format!("cannot enter {}: {e}", work.display()))?;
    let pictures = shoot(&result, size)?;
    for (name, (width, height, rgba)) in &pictures {
        let path = out.join(name);
        write_png(&path, *width, *height, rgba).map_err(|e| e.to_string())?;
        println!("{} {width}x{height}", path.display());
    }
    std::env::set_current_dir(&out).map_err(|e| e.to_string())?;
    fs::remove_dir_all(&work).map_err(|e| format!("cannot remove {}: {e}", work.display()))
}

fn parse_size(text: &str) -> Result<[u32; 2], String> {
    let bad = || format!("bad size '{text}', expected <width>x<height>");
    let (w, h) = text.split_once('x').ok_or_else(bad)?;
    Ok([w.parse().map_err(|_| bad())?, h.parse().map_err(|_| bad())?])
}

fn absolute(path: &Path) -> Result<PathBuf, String> {
    std::path::absolute(path).map_err(|e| format!("{}: {e}", path.display()))
}

type Picture = (u32, u32, Vec<u8>);

/// Editor, waveform and About, in this order of the session.
fn shoot(result: &Path, size: [u32; 2]) -> Result<Vec<(&'static str, Picture)>, String> {
    let app = App::new(
        Box::new(FixedDialog),
        None,
        None,
        Box::new(ReplayRunner {
            source: result.to_path_buf(),
            last: RunEvent::Idle,
        }),
    )
    .with_core_count(Box::new(EightCores));
    let renderer = Arc::new(Mutex::new(SoftwareRenderer::default()));
    let mut harness = Harness::builder()
        .with_size(Vec2::new(size[0] as f32, size[1] as f32))
        .with_pixels_per_point(1.0)
        .with_theme(egui::Theme::Light)
        .renderer(Textures(Arc::clone(&renderer)))
        .build_ui_state(|ui, app: &mut App| app.show(ui), app);
    harness.run();

    harness
        .get_by_role_and_label(Role::Button, "New project")
        .click();
    harness.run();
    let field = harness.get_by_role_and_label(Role::TextInput, NAME_LABEL);
    field.focus();
    field.type_text(PROJECT);
    harness.run();
    harness
        .get_by_role_and_label(Role::Button, "Create")
        .click();
    harness.run();
    let case = Path::new(PARENT)
        .join(PROJECT)
        .join("cases")
        .join(CASE_FILE);
    fs::write(&case, NETLIST).map_err(|e| format!("cannot write {}: {e}", case.display()))?;
    harness.run();
    harness.get_by_label(CASE_FILE).click();
    harness.run();
    let editor = render(&harness, &renderer)?;

    harness.get_by_role_and_label(Role::Button, "Run").click();
    harness.run();
    if harness.state().waveform().shown().len() != SHOWN.len() {
        return Err(format!(
            "result has {} signals, expected {} (buck example changed?)",
            harness.state().waveform().shown().len(),
            SHOWN.len()
        ));
    }
    for (index, on) in SHOWN.into_iter().enumerate() {
        harness.state_mut().waveform_mut().set_shown(index, on);
    }
    harness.run();
    for (label, time) in CURSOR_LABELS.iter().zip(CURSORS) {
        let field = harness.get_by_role_and_label(Role::TextInput, label);
        field.focus();
        field.type_text(time);
        harness.run();
    }
    // Focus away from the last field: no text cursor in the picture.
    harness.key_press(egui::Key::Escape);
    harness.run();
    let panel = harness.state().waveform();
    if let Some(error) = panel.error() {
        return Err(format!("waveform: {error}"));
    }
    if panel.file().is_none() {
        return Err("waveform did not open after the run".to_string());
    }
    let waveform = render(&harness, &renderer)?;

    harness.get_by_label("Help").click();
    harness.run();
    harness.get_by_label("About").click();
    harness.run();
    let about = render(&harness, &renderer)?;

    let social = social_preview(&waveform)?;
    Ok(vec![
        ("editor.png", editor),
        ("waveform.png", waveform),
        ("about.png", about),
        ("social-preview.png", social),
    ])
}

/// Hands the textures of every frame to the software renderer.
struct Textures(Arc<Mutex<SoftwareRenderer>>);

impl TestRenderer for Textures {
    fn handle_delta(&mut self, delta: &mut TexturesDelta) {
        if let Ok(mut renderer) = self.0.lock() {
            renderer.update(delta);
        }
        delta.clear();
    }
}

/// Last frame of `harness` as picture.
fn render<S>(
    harness: &Harness<'_, S>,
    renderer: &Mutex<SoftwareRenderer>,
) -> Result<Picture, String> {
    let ctx = &harness.ctx;
    let ppp = ctx.pixels_per_point();
    let size = ctx.content_rect().size() * ppp;
    let size = [size.x.round() as usize, size.y.round() as usize];
    let primitives = ctx.tessellate(harness.output().shapes.clone(), ppp);
    let background = ctx.global_style().visuals.panel_fill;
    let renderer = renderer
        .lock()
        .map_err(|_| "renderer lock poisoned".to_string())?;
    let image = renderer.render(&primitives, size, ppp, background);
    Ok((size[0] as u32, size[1] as u32, image_bytes(&image)))
}

/// Background of the social preview.
const SOCIAL_FILL: egui::Color32 = egui::Color32::from_rgb(0x1e, 0x29, 0x3b);
/// Size of the scaled window picture in the social preview.
const THUMB: [usize; 2] = [736, 460];

/// 1280 x 640: product name, one line, the waveform picture scaled down.
fn social_preview(shot: &Picture) -> Result<Picture, String> {
    let image = scale_down(shot, THUMB);
    let texture: Arc<Mutex<Option<egui::TextureHandle>>> = Arc::default();
    let renderer = Arc::new(Mutex::new(SoftwareRenderer::default()));
    let mut harness = Harness::builder()
        .with_size(Vec2::new(SOCIAL_SIZE[0] as f32, SOCIAL_SIZE[1] as f32))
        .with_pixels_per_point(1.0)
        .with_theme(egui::Theme::Light)
        .renderer(Textures(Arc::clone(&renderer)))
        .build_ui(move |ui| {
            let Ok(mut slot) = texture.lock() else {
                return;
            };
            let handle = slot
                .get_or_insert_with(|| {
                    // 1:1 texels: no sampling blur.
                    ui.ctx()
                        .load_texture("shot", image.clone(), egui::TextureOptions::NEAREST)
                })
                .clone();
            ui.painter()
                .rect_filled(ui.ctx().content_rect(), 0.0, SOCIAL_FILL);
            ui.vertical_centered(|ui| {
                ui.add_space(20.0);
                ui.label(
                    egui::RichText::new(TITLE)
                        .size(56.0)
                        .strong()
                        .color(egui::Color32::WHITE),
                );
                ui.label(
                    egui::RichText::new(
                        "Run circuit simulations, edit netlists, inspect waveforms",
                    )
                    .size(24.0)
                    .color(egui::Color32::from_rgb(0xcb, 0xd5, 0xe1)),
                );
                ui.add_space(20.0);
                ui.add(
                    egui::Image::new(&handle)
                        .fit_to_exact_size(Vec2::new(THUMB[0] as f32, THUMB[1] as f32))
                        .corner_radius(6.0),
                );
            });
        });
    harness.run();
    render(&harness, &renderer)
}

/// Area average: every target pixel is the mean of the source area it covers.
fn scale_down(shot: &Picture, size: [usize; 2]) -> egui::ColorImage {
    let (width, height, rgba) = shot;
    let (sw, sh) = (*width as usize, *height as usize);
    let fx = sw as f64 / size[0] as f64;
    let fy = sh as f64 / size[1] as f64;
    let weights = |from: f64, to: f64, limit: usize| -> Vec<(usize, f64)> {
        let first = from.floor() as usize;
        let last = (to.ceil() as usize).min(limit);
        (first..last)
            .map(|i| (i, (to.min(i as f64 + 1.0) - from.max(i as f64)).max(0.0)))
            .collect()
    };
    let mut pixels = Vec::with_capacity(size[0] * size[1]);
    for y in 0..size[1] {
        let rows = weights(y as f64 * fy, (y + 1) as f64 * fy, sh);
        for x in 0..size[0] {
            let cols = weights(x as f64 * fx, (x + 1) as f64 * fx, sw);
            let mut sum = [0.0_f64; 3];
            let mut total = 0.0;
            for &(row, wy) in &rows {
                for &(col, wx) in &cols {
                    let at = (row * sw + col) * 4;
                    for (n, value) in sum.iter_mut().enumerate() {
                        *value += f64::from(rgba[at + n]) * wx * wy;
                    }
                    total += wx * wy;
                }
            }
            let [r, g, b] = sum.map(|v| (v / total).round() as u8);
            pixels.push(egui::Color32::from_rgb(r, g, b));
        }
    }
    egui::ColorImage::new(size, pixels)
}
