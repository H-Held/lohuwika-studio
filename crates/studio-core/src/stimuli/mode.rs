// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Stimulus modes as form fields, and the preview curve of a stimulus.
//!
//! The text is `<mode> <arguments>`, the `.stim` syntax of LoHuWiKa#012
//! (`docs/api/library.md`, SPEC section 6.3). Studio splits and joins the
//! words only; whether they are valid decides `lohuwika check-project`. The
//! preview is a drawing for the user, not the engine's result.

use std::fs;
use std::path::{Path, PathBuf};

use crate::{format_value, spice_number};

/// Stimulus modes of the project file format 1.0 (`.stim` modes).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Constant,
    Steps,
    Ramp,
    /// `pwl file=<csv> [col=<name>]`: a curve from a table.
    Pwl,
    Sine,
    Profile,
    Random,
}

impl Mode {
    pub const ALL: [Self; 7] = [
        Self::Constant,
        Self::Steps,
        Self::Ramp,
        Self::Pwl,
        Self::Sine,
        Self::Profile,
        Self::Random,
    ];

    /// Word in the project file.
    pub const fn word(self) -> &'static str {
        match self {
            Self::Constant => "constant",
            Self::Steps => "steps",
            Self::Ramp => "ramp",
            Self::Pwl => "pwl",
            Self::Sine => "sine",
            Self::Profile => "profile",
            Self::Random => "random",
        }
    }

    /// Label in the mode list.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Constant => "constant",
            Self::Steps => "steps",
            Self::Ramp => "ramp",
            Self::Pwl => "curve (table)",
            Self::Sine => "sine",
            Self::Profile => "profile",
            Self::Random => "random (seeded)",
        }
    }

    /// Labels of the argument fields, in `.stim` order.
    pub const fn fields(self) -> &'static [&'static str] {
        match self {
            Self::Constant => &["value"],
            Self::Steps => &["time:value pairs"],
            Self::Ramp => &["from", "to", "start time (s)", "end time (s)"],
            Self::Pwl => &["file", "column (optional)"],
            Self::Sine => &[
                "offset",
                "amplitude",
                "frequency (Hz)",
                "phase (deg, optional)",
            ],
            Self::Profile => &["name"],
            Self::Random => &["mean", "sigma", "bandwidth (Hz)", "seed"],
        }
    }

    fn of_word(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|mode| mode.word() == word)
    }
}

/// Fields of `random` written by position (mean, sigma, bandwidth); the
/// seed follows as `seed=`.
const RANDOM_POSITIONAL: usize = 3;

/// A stimulus as mode and argument fields.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StimulusForm {
    pub mode: Mode,
    /// One entry per [`Mode::fields`].
    pub fields: Vec<String>,
}

impl StimulusForm {
    /// Empty fields of `mode`.
    pub fn new(mode: Mode) -> Self {
        Self {
            mode,
            fields: vec![String::new(); mode.fields().len()],
        }
    }

    /// Splits `<mode> <arguments>`. `None` for an unknown mode word or more
    /// words than the mode has fields; the editor shows the text as is then.
    pub fn parse(text: &str) -> Option<Self> {
        let mut words = text.split_whitespace();
        let mode = Mode::of_word(words.next()?)?;
        let rest: Vec<&str> = words.collect();
        let mut form = Self::new(mode);
        match mode {
            // As written, so a space typed at the end stays while typing.
            Mode::Steps => {
                let start = text.trim_start();
                form.fields[0] = start
                    .get(mode.word().len()..)
                    .unwrap_or_default()
                    .trim_start()
                    .to_string();
            }
            Mode::Pwl => {
                for word in rest {
                    if let Some(file) = word.strip_prefix("file=") {
                        form.fields[0] = file.to_string();
                    } else {
                        form.fields[1] = word.strip_prefix("col=")?.to_string();
                    }
                }
            }
            Mode::Random => {
                let mut plain = Vec::new();
                for word in rest {
                    match word.strip_prefix("seed=") {
                        Some(seed) => form.fields[3] = seed.to_string(),
                        None => plain.push(word),
                    }
                }
                if plain.len() > RANDOM_POSITIONAL {
                    return None;
                }
                for (field, word) in form.fields.iter_mut().zip(plain) {
                    *field = word.to_string();
                }
            }
            _ => {
                if rest.len() > form.fields.len() {
                    return None;
                }
                for (field, word) in form.fields.iter_mut().zip(rest) {
                    *field = word.to_string();
                }
            }
        }
        Some(form)
    }

    /// The first empty field that has a filled field after it, among the
    /// fields written by position (`pwl` and `steps` have none). The text of
    /// such a form would move the later values into the wrong fields, so the
    /// editor does not write it (studio#049).
    pub fn gap(&self) -> Option<usize> {
        let filled = |f: &String| !f.trim().is_empty();
        let fields = self.fields.get(..self.positional())?;
        let last = fields.iter().rposition(filled)?;
        fields[..last].iter().position(|f| !filled(f))
    }

    /// Number of fields written by position, at most the number of fields.
    fn positional(&self) -> usize {
        let count = match self.mode {
            Mode::Pwl | Mode::Steps => 0,
            Mode::Random => RANDOM_POSITIONAL,
            _ => self.fields.len(),
        };
        count.min(self.fields.len())
    }

    /// `<mode> <arguments>` as written into the project file. Empty fields
    /// are left out; check [`Self::gap`] first.
    pub fn text(&self) -> String {
        let field = |n: usize| self.fields.get(n).map_or("", |f| f.trim());
        let mut words = vec![self.mode.word().to_string()];
        match self.mode {
            Mode::Pwl => {
                words.push(format!("file={}", field(0)));
                if !field(1).is_empty() {
                    words.push(format!("col={}", field(1)));
                }
            }
            Mode::Steps => {
                let pairs = self.fields.first().map_or("", |f| f.trim_start());
                if !pairs.is_empty() {
                    words.push(pairs.to_string());
                }
            }
            _ => {
                words.extend(
                    (0..self.positional())
                        .map(field)
                        .filter(|f| !f.is_empty())
                        .map(str::to_string),
                );
                if self.mode == Mode::Random {
                    words.push(format!("seed={}", field(RANDOM_POSITIONAL)));
                }
            }
        }
        words.join(" ")
    }
}

/// Where a preview finds its files.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PreviewContext {
    /// Folder of the project file (`pwl` files are relative to it).
    pub project_dir: PathBuf,
    /// Part libraries, for `profiles/<name>.csv`.
    pub libraries: Vec<PathBuf>,
    /// `default` of the drive: its value before the first step.
    pub default: Option<f64>,
}

/// Preview of a stimulus: a curve, a band, or only a note.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Preview {
    /// `(time in s, value)`.
    pub points: Vec<(f64, f64)>,
    /// `(low, high)` drawn as a band over the time of the points.
    pub band: Option<(f64, f64)>,
    /// Shown under the plot; empty when there is nothing to say.
    pub note: String,
}

impl Preview {
    fn note(text: impl Into<String>) -> Self {
        Self {
            note: text.into(),
            ..Self::default()
        }
    }

    /// Smallest and largest value of points and band.
    pub fn value_range(&self) -> Option<(f64, f64)> {
        let values = self
            .points
            .iter()
            .map(|p| p.1)
            .chain(self.band.into_iter().flat_map(|(a, b)| [a, b]));
        values.fold(None, |range, v| match range {
            None => Some((v, v)),
            Some((lo, hi)) => Some((lo.min(v), hi.max(v))),
        })
    }

    /// First and last time of the points.
    pub fn time_range(&self) -> Option<(f64, f64)> {
        Some((self.points.first()?.0, self.points.last()?.0))
    }

    /// Text under the plot: `<low> .. <high> | <t0> .. <t1> s`, the value
    /// range and the drawn time range (studio#052). `None` without points.
    pub fn range_text(&self) -> Option<String> {
        let (t0, t1) = self.time_range()?;
        let (low, high) = self.value_range()?;
        Some(format!(
            "{} .. {} | {} .. {} s",
            format_value(low),
            format_value(high),
            format_value(t0),
            format_value(t1)
        ))
    }
}

/// Note of a value the preview cannot compute.
pub const NO_PREVIEW_VALUE: &str = "No preview: a value is no number (expression or typo)";

/// Note of the random preview.
pub const RANDOM_NOTE: &str =
    "The engine draws the series from the seed; shown: mean and mean ± sigma";

/// Points per period of a sine preview.
const SINE_POINTS: usize = 64;

/// Periods of a sine preview.
const SINE_PERIODS: usize = 3;

/// Preview of the stimulus `text` (`<mode> <arguments>`).
pub fn preview(text: &str, context: &PreviewContext) -> Preview {
    let Some(form) = StimulusForm::parse(text) else {
        return Preview::note(format!("No preview: '{}' is no stimulus mode", text.trim()));
    };
    let number = |n: usize| form.fields.get(n).and_then(|f| spice_number(f.trim()));
    match form.mode {
        Mode::Constant => match number(0) {
            Some(v) => curve(vec![(0.0, v), (1.0, v)]),
            None => Preview::note(NO_PREVIEW_VALUE),
        },
        Mode::Steps => steps(&form.fields[0], context.default),
        Mode::Ramp => match (number(0), number(1), number(2), number(3)) {
            (Some(from), Some(to), Some(t0), Some(t1)) if t1 > t0 => {
                // Nothing before 0 s: start with the value at 0 s.
                let end = if t1 > 0.0 { t1 * 1.25 } else { 1.0 };
                let at_zero = if t0 >= 0.0 {
                    from
                } else if t1 <= 0.0 {
                    to
                } else {
                    (to - from).mul_add(-t0 / (t1 - t0), from)
                };
                let mut points = vec![(0.0, at_zero)];
                if t0 > 0.0 {
                    points.push((t0, from));
                }
                if t1 > 0.0 {
                    points.push((t1, to));
                }
                points.push((end, to));
                curve(points)
            }
            (Some(_), Some(_), Some(_), Some(_)) => {
                Preview::note("No preview: the end time must be after the start time")
            }
            _ => Preview::note(NO_PREVIEW_VALUE),
        },
        Mode::Sine => match (number(0), number(1), number(2)) {
            (Some(offset), Some(amplitude), Some(freq)) if freq > 0.0 => {
                let phase = if form.fields[3].trim().is_empty() {
                    Some(0.0)
                } else {
                    number(3)
                };
                let Some(phase) = phase else {
                    return Preview::note(NO_PREVIEW_VALUE);
                };
                let n = SINE_POINTS * SINE_PERIODS;
                let points = (0..=n)
                    .map(|k| {
                        let t = k as f64 / (SINE_POINTS as f64 * freq);
                        let angle = 2.0 * std::f64::consts::PI * freq * t + phase.to_radians();
                        (t, amplitude.mul_add(angle.sin(), offset))
                    })
                    .collect();
                curve(points)
            }
            (Some(_), Some(_), Some(_)) => {
                Preview::note("No preview: the frequency must be above 0 Hz")
            }
            _ => Preview::note(NO_PREVIEW_VALUE),
        },
        Mode::Pwl => {
            let file = form.fields[0].trim();
            if file.is_empty() {
                return Preview::note("No preview: no file");
            }
            table(&context.project_dir.join(file), form.fields[1].trim())
        }
        Mode::Profile => {
            let name = form.fields[0].trim();
            let found = (!name.is_empty())
                .then(|| {
                    context
                        .libraries
                        .iter()
                        .map(|dir| dir.join("profiles").join(format!("{name}.csv")))
                        .find(|file| file.is_file())
                })
                .flatten();
            match found {
                Some(file) => table(&file, ""),
                _ => Preview::note(format!(
                    "No preview: profile '{name}' is in no part library"
                )),
            }
        }
        Mode::Random => match (number(0), number(1), number(2)) {
            (Some(mean), Some(sigma), Some(bandwidth)) if bandwidth > 0.0 => {
                let end = 100.0 / bandwidth;
                Preview {
                    points: vec![(0.0, mean), (end, mean)],
                    band: Some((mean - sigma.abs(), mean + sigma.abs())),
                    note: RANDOM_NOTE.to_string(),
                }
            }
            _ => Preview::note(NO_PREVIEW_VALUE),
        },
    }
}

fn curve(points: Vec<(f64, f64)>) -> Preview {
    Preview {
        points,
        ..Preview::default()
    }
}

/// `t0:v0 t1:v1 ...`: each value holds until the next time; `default`
/// before the first time. Nothing before 0 s.
fn steps(text: &str, default: Option<f64>) -> Preview {
    let mut pairs = Vec::new();
    for word in text.split_whitespace() {
        let parsed = word
            .split_once(':')
            .and_then(|(t, v)| Some((spice_number(t)?, spice_number(v)?)));
        match parsed {
            Some(pair) => pairs.push(pair),
            None => return Preview::note(NO_PREVIEW_VALUE),
        }
    }
    let Some(&(last, _)) = pairs.last() else {
        return Preview::note("No preview: no time:value pair");
    };
    if pairs.windows(2).any(|w| w[1].0 <= w[0].0) {
        return Preview::note("No preview: the times must increase");
    }
    let end = if last > 0.0 { last * 1.25 } else { 1.0 };
    let mut points = Vec::new();
    let mut current = default;
    for (t, v) in pairs {
        if t <= 0.0 {
            current = Some(v);
            continue;
        }
        if points.is_empty()
            && let Some(before) = current
        {
            points.push((0.0, before));
        }
        if let Some(before) = current {
            points.push((t, before));
        }
        points.push((t, v));
        current = Some(v);
    }
    if let Some(v) = current {
        if points.is_empty() {
            points.push((0.0, v));
        }
        points.push((end, v));
    }
    curve(points)
}

/// Curve of a measurement file (SPEC section 19): `#` lines, header
/// `time[s]` or `time[ms]`, then `name[unit]` columns. `column`: a name;
/// empty: the first value column. Values as in the file, without unit
/// conversion.
fn table(file: &Path, column: &str) -> Preview {
    let text = match fs::read_to_string(file) {
        Ok(text) => text,
        Err(error) => {
            return Preview::note(format!(
                "No preview: cannot read '{}': {error}",
                file.display()
            ));
        }
    };
    let mut lines = text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'));
    let Some(header) = lines.next() else {
        return Preview::note("No preview: the file has no header");
    };
    let names: Vec<&str> = header.split(',').map(str::trim).collect();
    let time_scale = match names.first().copied() {
        Some("time[s]") => 1.0,
        Some("time[ms]") => 1e-3,
        _ => return Preview::note("No preview: the first column must be time[s] or time[ms]"),
    };
    let index = if column.is_empty() {
        1
    } else {
        match names
            .iter()
            .position(|name| name.split('[').next() == Some(column))
        {
            Some(index) => index,
            None => return Preview::note(format!("No preview: no column '{column}'")),
        }
    };
    let unit = names
        .get(index)
        .and_then(|name| name.split_once('['))
        .map(|(_, unit)| unit.trim_end_matches(']').to_string())
        .unwrap_or_default();
    let mut points = Vec::new();
    for line in lines {
        let fields: Vec<&str> = line.split(',').map(str::trim).collect();
        let t = fields.first().and_then(|f| f.parse::<f64>().ok());
        let v = fields.get(index).and_then(|f| f.parse::<f64>().ok());
        match (t, v) {
            (Some(t), Some(v)) => points.push((t * time_scale, v)),
            _ => return Preview::note("No preview: a row is no list of numbers"),
        }
    }
    if points.len() < 2 {
        return Preview::note("No preview: the file needs at least 2 rows");
    }
    Preview {
        points,
        band: None,
        note: if unit.is_empty() {
            String::new()
        } else {
            format!("Values in {unit}, as in the file")
        },
    }
}
