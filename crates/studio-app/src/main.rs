// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Desktop application of LoHuWiKa Studio.

use std::process::ExitCode;

use lohuwika_studio::{App, NativeDialog, TITLE, error_line, print_error};
use studio_core::{CliRunner, Error, Settings, recent_file, settings_file};

fn start_error(error: &dyn std::fmt::Display) -> String {
    error_line(&Error::Start {
        reason: error.to_string(),
    })
}

fn main() -> ExitCode {
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };
    let settings_file = settings_file();
    let engine = settings_file
        .as_deref()
        .map(Settings::load)
        .unwrap_or_default()
        .lohuwika_path;
    let app = App::new(
        Box::new(NativeDialog),
        recent_file(),
        settings_file,
        Box::new(CliRunner::new(engine)),
    );
    match eframe::run_native(TITLE, options, Box::new(|_| Ok(Box::new(app)))) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            print_error(&start_error(&error));
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_start_error_with_code_and_reason() {
        assert_eq!(
            start_error(&"no graphics adapter"),
            "error STU004: cannot start: no graphics adapter"
        );
    }
}
