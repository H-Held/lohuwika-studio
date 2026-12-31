// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Firmware setting of a case (studio#009 R1): firmware file, emu target
//! from `lohuwika-emu list-targets`, pin map. Kept in `studio-project.toml`;
//! logic in `studio_core::cosim`.

use std::path::{Path, PathBuf};

use eframe::egui;
use studio_core::{CaseFirmware, Error, TargetList, read_case_firmware, write_case_firmware};

use crate::error_label;

/// Heading of the firmware section of a case (closed unless the case has
/// firmware).
pub const FIRMWARE_HEADING: &str = "Firmware";

/// Checkbox: the case runs with firmware.
pub const FIRMWARE_CHECKBOX: &str = "Run with firmware (lohuwika-emu)";

/// Label of the firmware file field.
pub const FIRMWARE_FILE_LABEL: &str = "Firmware file (relative to the project)";

/// Label of the pin map field.
pub const PINS_LABEL: &str = "Pin map, cosim TOML (relative to the project, optional)";

/// Label above the target list.
pub const TARGET_LABEL: &str = "Target";

/// Button that writes the setting to the project file.
pub const SAVE_FIRMWARE: &str = "Save firmware setting";

/// Button that reads `list-targets` again.
pub const RELOAD_TARGETS: &str = "Reload targets";

/// Firmware section of the selected case.
pub struct FirmwarePanel {
    emu: Option<PathBuf>,
    /// Project folder and case file name the fields belong to.
    case: Option<(PathBuf, String)>,
    enabled: bool,
    file: String,
    target: String,
    pins: String,
    targets: TargetList,
    /// Targets were asked for since the program changed.
    asked: bool,
    error: Option<Error>,
}

impl FirmwarePanel {
    /// `emu`: lohuwika-emu for `list-targets`; `None`: not found.
    pub fn new(emu: Option<PathBuf>) -> Self {
        Self {
            emu,
            case: None,
            enabled: false,
            file: String::new(),
            target: String::new(),
            pins: String::new(),
            targets: TargetList::default(),
            asked: false,
            error: None,
        }
    }

    /// Other lohuwika-emu program; the targets are read again.
    pub fn set_emu(&mut self, emu: Option<PathBuf>) {
        self.emu = emu;
        self.asked = false;
    }

    /// lohuwika-emu program; `None`: not found.
    pub fn emu(&self) -> Option<&Path> {
        self.emu.as_deref()
    }

    /// Target list of `list-targets`.
    pub const fn targets(&self) -> &TargetList {
        &self.targets
    }

    /// Error of the last read or write (`STU084`, `STU085`, `STU014`, ...).
    pub const fn error(&self) -> Option<&Error> {
        self.error.as_ref()
    }

    pub fn set_error(&mut self, error: Error) {
        self.error = Some(error);
    }

    /// Fields of `case` in `project_dir`, read from the project file when the
    /// case changes.
    pub fn select(&mut self, project_dir: &Path, case: &Path) {
        let name = case_name(case);
        if self
            .case
            .as_ref()
            .is_some_and(|(dir, n)| dir == project_dir && *n == name)
        {
            return;
        }
        self.case = Some((project_dir.to_path_buf(), name.clone()));
        self.error = None;
        let setting = match read_case_firmware(project_dir, &name) {
            Ok(setting) => setting,
            Err(error) => {
                self.error = Some(error);
                None
            }
        };
        self.enabled = setting.is_some();
        let text =
            |path: Option<&PathBuf>| path.map(|p| p.display().to_string()).unwrap_or_default();
        self.file = text(setting.as_ref().map(|s| &s.file));
        self.target = setting
            .as_ref()
            .map(|s| s.target.clone())
            .unwrap_or_default();
        self.pins = text(setting.as_ref().and_then(|s| s.pins.as_ref()));
    }

    /// No case selected.
    pub fn clear(&mut self) {
        self.case = None;
        self.error = None;
    }

    /// Setting in the fields; `None` when firmware is off.
    pub fn setting(&self) -> Option<CaseFirmware> {
        self.enabled.then(|| CaseFirmware {
            file: PathBuf::from(self.file.trim()),
            target: self.target.clone(),
            pins: Some(self.pins.trim())
                .filter(|pins| !pins.is_empty())
                .map(PathBuf::from),
        })
    }

    /// Writes the fields to the project file.
    pub fn save(&mut self) {
        let Some((dir, name)) = self.case.clone() else {
            return;
        };
        let setting = self.setting();
        if let Some(setting) = &setting
            && (setting.file.as_os_str().is_empty() || setting.target.is_empty())
        {
            self.error = Some(Error::InvalidFirmwareSetting {
                case: name,
                reason: "choose a firmware file and a target".to_string(),
            });
            return;
        }
        self.error = write_case_firmware(&dir, &name, setting.as_ref()).err();
    }

    pub fn show(&mut self, ui: &mut egui::Ui) {
        self.targets.poll();
        if self.targets.is_loading() {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(50));
        }
        let Some((_, case)) = self.case.clone() else {
            return;
        };
        // Closed unless the case has firmware: the run panel stays short.
        egui::CollapsingHeader::new(FIRMWARE_HEADING)
            .id_salt(("firmware", case))
            .default_open(self.enabled)
            .show(ui, |ui| self.fields(ui));
        if let Some(error) = &self.error {
            error_label(ui, error);
        }
    }
}

impl FirmwarePanel {
    /// Body of the section: checkbox, file, targets, pin map, Save.
    fn fields(&mut self, ui: &mut egui::Ui) {
        ui.checkbox(&mut self.enabled, FIRMWARE_CHECKBOX);
        if self.enabled {
            if !self.asked {
                self.asked = true;
                self.targets.load(self.emu.clone());
            }
            let label = ui.label(FIRMWARE_FILE_LABEL);
            ui.text_edit_singleline(&mut self.file)
                .labelled_by(label.id);
            ui.horizontal(|ui| {
                ui.label(TARGET_LABEL);
                if ui.button(RELOAD_TARGETS).clicked() {
                    self.targets.load(self.emu.clone());
                }
            });
            if self.targets.is_loading() {
                ui.weak("reading targets ...");
            }
            for target in self.targets.targets() {
                let text = format!("{} ({}, {})", target.id, target.name, target.status);
                ui.radio_value(&mut self.target, target.id.clone(), text);
            }
            if let Some(error) = self.targets.error() {
                error_label(ui, error);
            }
            let label = ui.label(PINS_LABEL);
            ui.text_edit_singleline(&mut self.pins)
                .labelled_by(label.id);
        }
        if ui.button(SAVE_FIRMWARE).clicked() {
            self.save();
        }
    }
}

/// File name of a case, the key of its firmware setting.
pub fn case_name(case: &Path) -> String {
    case.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}
