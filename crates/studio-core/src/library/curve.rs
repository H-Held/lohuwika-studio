// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Table fields (`[[curves]]` with a CSV file) for the curve preview.

use std::fs;
use std::path::Path;

use crate::Error;

/// Preview text for a curve with fewer than 2 points.
pub const NEED_POINTS: &str = "Need at least 2 points";

/// A `[[curves]]` entry of a part.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CurveRef {
    pub name: String,
    /// CSV file, relative to the part file.
    pub file: String,
    /// Column names.
    pub x: String,
    pub y: String,
    pub x_unit: String,
    pub y_unit: String,
}

impl CurveRef {
    /// Axis title `<column> [<unit>]`.
    pub fn x_title(&self) -> String {
        axis_title(&self.x, &self.x_unit)
    }

    pub fn y_title(&self) -> String {
        axis_title(&self.y, &self.y_unit)
    }
}

fn axis_title(name: &str, unit: &str) -> String {
    if unit.is_empty() {
        name.to_string()
    } else {
        format!("{name} [{unit}]")
    }
}

/// What the editor shows for a curve.
#[derive(Clone, Debug, PartialEq)]
pub enum CurvePreview {
    /// At least 2 points `[x, y]`, in file order.
    Plot(Vec<[f64; 2]>),
    /// Fewer than 2 points: [`NEED_POINTS`].
    TooFewPoints,
    Error(Error),
}

/// Reads the curve of a part in `part_dir`.
pub fn curve_preview(part_dir: &Path, curve: &CurveRef) -> CurvePreview {
    match read_curve(&part_dir.join(&curve.file), curve) {
        Ok(points) if points.len() < 2 => CurvePreview::TooFewPoints,
        Ok(points) => CurvePreview::Plot(points),
        Err(error) => CurvePreview::Error(error),
    }
}

/// Points of the columns `curve.x` and `curve.y` of a CSV file: `#` lines are
/// comments, the first line names the columns, an optional second line
/// without numbers gives the units.
pub fn read_curve(file: &Path, curve: &CurveRef) -> Result<Vec<[f64; 2]>, Error> {
    let fail = |reason: String| Error::CannotReadCurve {
        path: file.to_path_buf(),
        reason,
    };
    let text = fs::read_to_string(file).map_err(|error| fail(error.to_string()))?;
    let mut lines = text
        .lines()
        .enumerate()
        .map(|(index, line)| (index + 1, line.trim()))
        .filter(|(_, line)| !line.is_empty() && !line.starts_with('#'));
    let Some((_, header)) = lines.next() else {
        return Err(fail("no header line".to_string()));
    };
    let names: Vec<&str> = header.split(',').map(str::trim).collect();
    let column = |name: &str| {
        names
            .iter()
            .position(|column| *column == name)
            .ok_or_else(|| fail(format!("column '{name}' missing")))
    };
    let (x, y) = (column(&curve.x)?, column(&curve.y)?);
    let mut points = Vec::new();
    let mut units_allowed = true;
    for (number, line) in lines {
        let cells: Vec<&str> = line.split(',').map(str::trim).collect();
        let cell = |index: usize| cells.get(index).and_then(|c| c.parse::<f64>().ok());
        match (cell(x), cell(y)) {
            (Some(x), Some(y)) => points.push([x, y]),
            // The unit line right after the header.
            _ if units_allowed && cells.iter().all(|c| c.parse::<f64>().is_err()) => {}
            _ => return Err(fail(format!("line {number}: not a number"))),
        }
        units_allowed = false;
    }
    Ok(points)
}
