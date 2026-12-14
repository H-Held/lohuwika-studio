// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! PNG export of the view (R6).

use std::fs::File;
use std::io::{BufWriter, Write as _};
use std::path::Path;

use crate::Error;

/// Writes `rgba` (8 bit, `width * height * 4` bytes, not premultiplied) as
/// PNG to `path`. Errors: `STU072`.
pub fn write_png(path: &Path, width: u32, height: u32, rgba: &[u8]) -> Result<(), Error> {
    let error = |reason: String| Error::CannotWritePng {
        path: path.to_path_buf(),
        reason,
    };
    let file = File::create(path).map_err(|e| error(e.to_string()))?;
    let mut out = BufWriter::new(file);
    let mut encoder = png::Encoder::new(&mut out, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder
        .write_header()
        .and_then(|mut writer| {
            writer.write_image_data(rgba)?;
            writer.finish()
        })
        .and_then(|()| out.flush().map_err(png::EncodingError::from))
        .map_err(|e| {
            // No broken file is left behind.
            let _ = std::fs::remove_file(path);
            error(e.to_string())
        })
}
