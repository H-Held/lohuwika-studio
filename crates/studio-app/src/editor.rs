// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Netlist editor of the selected case (studio#015). Logic lives in
//! `studio_core` (`CaseDoc`, `line_messages`, `CaseCheck`); this file draws
//! and colours. Colours are display only: no SPICE parsing, errors come only
//! from LoHuWiKa.

use std::collections::BTreeMap;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use eframe::egui;
use egui::text::{CCursor, CCursorRange, LayoutJob, TextFormat};
use egui::{Color32, FontId, Key, KeyboardShortcut, Modifiers};
use studio_core::{
    CaseCheck, CaseChecker, CaseDoc, CliCaseChecker, Error, LineMessage, RunControl, RunEvent,
    line_messages, line_of, line_range, new_case,
};

use crate::{TITLE, error_label, error_line};

/// Button that writes the case file.
pub const SAVE_CASE_BUTTON: &str = "Save case";
/// Button that creates a case from the template.
pub const NEW_CASE_BUTTON: &str = "New case";
/// Button of `lohuwika check`; only shown if LoHuWiKa offers it.
pub const CHECK_BUTTON: &str = "Check";
/// Label of the netlist text field.
pub const NETLIST_LABEL: &str = "Netlist";
/// Label of the find field.
pub const FIND_LABEL: &str = "Find";
/// Button that finds the next place.
pub const FIND_NEXT_BUTTON: &str = "Find next";
/// Heading of the LoHuWiKa message list.
pub const MESSAGES_HEADING: &str = "Messages from LoHuWiKa";
/// Choices of the `STU130` dialog.
pub const RELOAD_BUTTON: &str = "Reload";
pub const KEEP_BUTTON: &str = "Keep my version";

/// How often the window redraws while a check is asked or runs.
const CHECK_REPAINT: Duration = Duration::from_millis(100);

/// Colour class of a piece of netlist text (display only).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Token {
    Plain,
    /// `*` line, or text after `;`.
    Comment,
    /// First word starting with `.`.
    Directive,
    /// First letter of an element line (`R`, `C`, `V`, ...).
    Element,
    /// Word starting with a digit, or a sign or `.` and a digit.
    Value,
}

fn is_separator(c: char) -> bool {
    c.is_whitespace() || matches!(c, '(' | ')' | ',' | '=')
}

fn is_value(word: &str) -> bool {
    let mut chars = word.chars();
    match chars.next() {
        Some(c) if c.is_ascii_digit() => true,
        Some('-' | '+' | '.') => chars.next().is_some_and(|c| c.is_ascii_digit()),
        _ => false,
    }
}

/// Colour classes of one line (without line end); ranges are relative.
fn line_tokens(line: &str, out: &mut Vec<(Range<usize>, Token)>, base: usize) {
    let code_end = if line.trim_start().starts_with('*') {
        0
    } else {
        line.find(';').unwrap_or(line.len())
    };
    let code = &line[..code_end];
    let mut first = true;
    let mut pos = 0;
    while pos < code.len() {
        let rest = &code[pos..];
        let gap = rest.find(|c: char| !is_separator(c)).unwrap_or(rest.len());
        if gap > 0 {
            out.push((base + pos..base + pos + gap, Token::Plain));
            pos += gap;
            continue;
        }
        let len = rest.find(is_separator).unwrap_or(rest.len());
        let word = &rest[..len];
        let start = base + pos;
        if first && word.starts_with('.') {
            out.push((start..start + len, Token::Directive));
        } else if first && word.starts_with(|c: char| c.is_ascii_alphabetic()) {
            let letter = word.chars().next().map_or(1, char::len_utf8);
            out.push((start..start + letter, Token::Element));
            if len > letter {
                out.push((start + letter..start + len, Token::Plain));
            }
        } else if !first && is_value(word) {
            out.push((start..start + len, Token::Value));
        } else {
            out.push((start..start + len, Token::Plain));
        }
        first = false;
        pos += len;
    }
    if code_end < line.len() {
        out.push((base + code_end..base + line.len(), Token::Comment));
    }
}

/// Colour classes of `text`, in order, covering every byte. No range spans
/// two lines.
pub fn tokens(text: &str) -> Vec<(Range<usize>, Token)> {
    let mut out = Vec::new();
    let mut start = 0;
    for part in text.split_inclusive('\n') {
        let body = part.trim_end_matches(['\n', '\r']);
        line_tokens(body, &mut out, start);
        if body.len() < part.len() {
            out.push((start + body.len()..start + part.len(), Token::Plain));
        }
        start += part.len();
    }
    out
}

/// Text colour of a class; `plain` for [`Token::Plain`].
pub fn token_color(token: Token, plain: Color32) -> Color32 {
    match token {
        Token::Plain => plain,
        Token::Comment => Color32::from_rgb(110, 150, 90),
        Token::Directive => Color32::from_rgb(70, 130, 220),
        Token::Element => Color32::from_rgb(220, 120, 40),
        Token::Value => Color32::from_rgb(170, 90, 200),
    }
}

/// Coloured text; lines in `marked` (1-based) get `mark` as background.
pub fn layout_job(
    text: &str,
    marked: &BTreeMap<usize, String>,
    font: &FontId,
    plain: Color32,
    mark: Color32,
) -> LayoutJob {
    let mut job = LayoutJob::default();
    // 1-based line of the token; `tokens` never spans two lines, so only a
    // line end token moves it on.
    let mut line = 1;
    for (range, token) in tokens(text) {
        let format = TextFormat {
            font_id: font.clone(),
            color: token_color(token, plain),
            background: if marked.contains_key(&line) {
                mark
            } else {
                Color32::TRANSPARENT
            },
            ..Default::default()
        };
        let part = &text[range];
        line += part.matches('\n').count();
        job.append(part, 0.0, format);
    }
    job
}

/// Editor of one case at a time.
pub struct CaseEditor {
    doc: Option<CaseDoc>,
    error: Option<Error>,
    messages: Vec<LineMessage>,
    /// Case the messages belong to.
    messages_case: Option<PathBuf>,
    find: String,
    find_from: usize,
    status: String,
    /// Bytes to select in the text field in the next frame.
    select: Option<Range<usize>>,
    check: CaseCheck,
    run_state: RunEvent,
    title: String,
}

impl Default for CaseEditor {
    fn default() -> Self {
        Self::new(Arc::new(CliCaseChecker::new(None)))
    }
}

impl CaseEditor {
    pub fn new(checker: Arc<dyn CaseChecker>) -> Self {
        Self {
            doc: None,
            error: None,
            messages: Vec::new(),
            messages_case: None,
            find: String::new(),
            find_from: 0,
            status: String::new(),
            select: None,
            check: CaseCheck::new(checker),
            run_state: RunEvent::Idle,
            title: TITLE.to_string(),
        }
    }

    /// Checker of the Check button; asked again from now on.
    pub fn set_checker(&mut self, checker: Arc<dyn CaseChecker>) {
        self.check = CaseCheck::new(checker);
    }

    pub const fn doc(&self) -> Option<&CaseDoc> {
        self.doc.as_ref()
    }

    /// Last error of the editor (`STU131`, `STU132`, `STU014`, ...).
    pub const fn error(&self) -> Option<&Error> {
        self.error.as_ref()
    }

    /// LoHuWiKa messages of the last run or check.
    pub fn messages(&self) -> &[LineMessage] {
        &self.messages
    }

    /// True while LoHuWiKa has not yet answered whether it offers the check
    /// (asked on a thread from the first frame with an open case).
    pub const fn check_asking(&self) -> bool {
        self.check.asking()
    }

    /// Status line: `Line <n>` after a jump or find, `not found`.
    pub fn status(&self) -> &str {
        &self.status
    }

    /// Window title: `LoHuWiKa Studio - <case>`, `*` while not saved.
    pub fn window_title(&self) -> String {
        self.doc.as_ref().map_or_else(
            || TITLE.to_string(),
            |doc| format!("{TITLE} - {}", self.case_title(doc)),
        )
    }

    fn case_title(&self, doc: &CaseDoc) -> String {
        let name = crate::file_name(doc.path());
        if doc.is_modified() {
            format!("{name} *")
        } else {
            name
        }
    }

    /// Opens `case`; a modified case open before is saved first. False if
    /// that save failed or `case` cannot be read.
    pub fn open(&mut self, case: &Path) -> bool {
        if self.doc.as_ref().is_some_and(|doc| doc.path() == case) {
            return true;
        }
        if !self.leave() {
            return false;
        }
        match CaseDoc::open(case) {
            Ok(doc) => {
                self.doc = Some(doc);
                self.error = None;
                self.status.clear();
                self.find_from = 0;
                self.select = None;
                true
            }
            Err(error) => {
                self.doc = None;
                self.error = Some(error);
                false
            }
        }
    }

    /// Saves a modified case before it is left. False (case stays open) on a
    /// save error or while the `STU130` question is open.
    pub fn leave(&mut self) -> bool {
        let Some(doc) = self.doc.as_ref() else {
            return true;
        };
        if doc.conflict().is_some() {
            return false;
        }
        !doc.is_modified() || self.save()
    }

    /// Leaves and closes the case. False as [`Self::leave`].
    pub fn close(&mut self) -> bool {
        if !self.leave() {
            return false;
        }
        self.doc = None;
        self.messages.clear();
        self.messages_case = None;
        true
    }

    /// Writes the case. On error `STU131` the text stays in the editor.
    pub fn save(&mut self) -> bool {
        let Some(doc) = self.doc.as_mut() else {
            return true;
        };
        match doc.save() {
            Ok(()) => {
                self.error = None;
                true
            }
            Err(error) => {
                self.error = Some(error);
                false
            }
        }
    }

    /// Before a run of `case`: saves it if it is open and modified. False if
    /// the save failed; then the run must not start.
    pub fn save_for_run(&mut self, case: &Path) -> bool {
        let modified = self
            .doc
            .as_ref()
            .is_some_and(|doc| doc.path() == case && doc.is_modified());
        !modified || self.save()
    }

    /// Creates a case from the template in `cases_dir` and opens it.
    pub fn new_case(&mut self, cases_dir: &Path) -> Option<PathBuf> {
        if !self.leave() {
            return None;
        }
        match new_case(cases_dir) {
            Ok(path) => self.open(&path).then_some(path),
            Err(error) => {
                self.error = Some(error);
                None
            }
        }
    }

    pub fn undo(&mut self) {
        if let Some(doc) = self.doc.as_mut() {
            doc.undo();
        }
    }

    pub fn redo(&mut self) {
        if let Some(doc) = self.doc.as_mut() {
            doc.redo();
        }
    }

    /// Selects line `line` and scrolls there. Nothing beyond the end.
    pub fn jump(&mut self, line: usize) {
        let Some(doc) = self.doc.as_ref() else {
            return;
        };
        if let Some(range) = line_range(doc.text(), line) {
            self.select = Some(range);
            self.status = format!("Line {line}");
        }
    }

    /// Finds the text of the find field after the last place.
    pub fn find_next(&mut self) {
        let Some(doc) = self.doc.as_ref() else {
            return;
        };
        if let Some(range) = doc.find(&self.find, self.find_from) {
            self.status = format!("Line {}", line_of(doc.text(), range.start));
            self.find_from = range.end;
            self.select = Some(range);
        } else {
            self.status = "not found".to_string();
        }
    }

    /// Takes the messages of an ended run. Call once per frame after
    /// `RunControl::poll`.
    pub fn update_run(&mut self, run: &RunControl) {
        let state = run.state();
        if *state == self.run_state {
            return;
        }
        self.run_state = state.clone();
        match state {
            RunEvent::Running => self.messages.clear(),
            RunEvent::Finished { .. } | RunEvent::Failed { .. } | RunEvent::Partial { .. } => {
                if let Some(case) = run.case() {
                    let failed =
                        matches!(state, RunEvent::Failed { .. } | RunEvent::Partial { .. });
                    self.messages = line_messages(&run.stderr(), case, failed);
                    self.messages_case = Some(case.to_path_buf());
                }
            }
            RunEvent::Idle | RunEvent::Stopped => {}
        }
    }

    fn poll_check(&mut self) {
        if let Some((case, result)) = self.check.poll() {
            match result {
                Ok(outcome) => {
                    self.messages = line_messages(&outcome.stderr, &case, !outcome.success);
                    self.messages_case = Some(case);
                    self.status = if outcome.success {
                        "Check passed".to_string()
                    } else {
                        "Check failed".to_string()
                    };
                }
                Err(error) => self.error = Some(error),
            }
        }
    }

    /// Messages with a line in the open case: line -> text (several joined).
    fn marks(&self) -> BTreeMap<usize, String> {
        let mut marks: BTreeMap<usize, String> = BTreeMap::new();
        let Some(doc) = self.doc.as_ref() else {
            return marks;
        };
        if self.messages_case.as_deref() != Some(doc.path()) {
            return marks;
        }
        for message in &self.messages {
            if let Some(line) = message.line {
                marks
                    .entry(line)
                    .and_modify(|text| {
                        text.push('\n');
                        text.push_str(&message.text);
                    })
                    .or_insert_with(|| message.text.clone());
            }
        }
        marks
    }

    /// Asks before the window closes: a modified case is saved first; on a
    /// save error the window stays open.
    pub fn on_close_request(&mut self, ui: &egui::Ui) {
        if ui.input(|input| input.viewport().close_requested()) && !self.leave() {
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::CancelClose);
        }
    }

    /// Draws the editor as a right panel while a case is open. Call before
    /// the central panel. A case outside `project_dir` is closed.
    pub fn show(&mut self, ui: &mut egui::Ui, project_dir: Option<&Path>) {
        let outside = self
            .doc
            .as_ref()
            .is_some_and(|doc| project_dir.is_none_or(|dir| !doc.path().starts_with(dir)));
        if outside {
            self.close();
        }
        self.poll_check();
        if self.check.is_running() {
            ui.ctx().request_repaint_after(CHECK_REPAINT);
        }
        if let Some(doc) = self.doc.as_mut() {
            doc.check_disk();
        }
        if self.doc.is_some() {
            egui::Panel::right("case_editor")
                .resizable(true)
                .default_size(520.0)
                .show(ui, |ui| self.panel(ui));
            self.conflict_dialog(ui);
        }
        let title = self.window_title();
        if title != self.title {
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.title = title;
        }
    }

    fn shortcuts(&mut self, ui: &egui::Ui) {
        let pressed = |modifiers, key| {
            ui.input_mut(|input| input.consume_shortcut(&KeyboardShortcut::new(modifiers, key)))
        };
        // Ctrl+Shift+Z first: Ctrl+Z would match it too.
        if pressed(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z)
            || pressed(Modifiers::COMMAND, Key::Y)
        {
            self.redo();
        }
        if pressed(Modifiers::COMMAND, Key::Z) {
            self.undo();
        }
        if pressed(Modifiers::COMMAND, Key::S) {
            self.save();
        }
    }

    fn panel(&mut self, ui: &mut egui::Ui) {
        self.shortcuts(ui);
        let Some(doc) = self.doc.as_ref() else {
            return;
        };
        let path = doc.path().to_path_buf();
        let (can_undo, can_redo) = (doc.can_undo(), doc.can_redo());
        ui.heading(format!("Editor: {}", self.case_title(doc)));
        ui.horizontal(|ui| {
            if ui.button(SAVE_CASE_BUTTON).clicked() {
                self.save();
            }
            if ui
                .add_enabled(can_undo, egui::Button::new("Undo"))
                .clicked()
            {
                self.undo();
            }
            if ui
                .add_enabled(can_redo, egui::Button::new("Redo"))
                .clicked()
            {
                self.redo();
            }
            if self.check.offered() {
                let idle = !self.check.is_running();
                if ui
                    .add_enabled(idle, egui::Button::new(CHECK_BUTTON))
                    .clicked()
                    && self.save_for_run(&path)
                {
                    self.messages.clear();
                    self.status = "Checking".to_string();
                    self.check.start(&path);
                    ui.ctx().request_repaint_after(CHECK_REPAINT);
                }
            } else if self.check.asking() {
                // Still asking the engine: look again soon.
                ui.ctx().request_repaint_after(CHECK_REPAINT);
            }
        });
        ui.horizontal(|ui| {
            let label = ui.label(FIND_LABEL);
            let field = ui
                .text_edit_singleline(&mut self.find)
                .labelled_by(label.id);
            if field.changed() {
                self.find_from = 0;
            }
            let enter = field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
            if ui.button(FIND_NEXT_BUTTON).clicked() || enter {
                self.find_next();
            }
            ui.label(&self.status);
        });
        if let Some(error) = &self.error {
            error_label(ui, error);
        }
        self.message_list(ui);
        ui.separator();
        self.text(ui);
    }

    fn message_list(&mut self, ui: &mut egui::Ui) {
        let Some(doc) = self.doc.as_ref() else {
            return;
        };
        if self.messages.is_empty() || self.messages_case.as_deref() != Some(doc.path()) {
            return;
        }
        ui.label(MESSAGES_HEADING);
        let mut jump = None;
        egui::ScrollArea::vertical()
            .id_salt("case_messages")
            .max_height(120.0)
            .show(ui, |ui| {
                for message in &self.messages {
                    let line = message
                        .line
                        .filter(|line| line_range(doc.text(), *line).is_some());
                    if let Some(line) = line {
                        if ui
                            .link(&message.text)
                            .on_hover_text(format!("Go to line {line}"))
                            .clicked()
                        {
                            jump = Some(line);
                        }
                    } else {
                        ui.colored_label(ui.visuals().error_fg_color, &message.text);
                    }
                }
            });
        if let Some(line) = jump {
            self.jump(line);
        }
    }

    fn text(&mut self, ui: &mut egui::Ui) {
        let marks = self.marks();
        let Some(doc) = self.doc.as_mut() else {
            return;
        };
        let mut text = doc.text().to_string();
        let font = egui::TextStyle::Monospace.resolve(ui.style());
        let plain = ui.visuals().text_color();
        let error = ui.visuals().error_fg_color;
        let mark = error.gamma_multiply(0.25);
        let rows = text.split('\n').count();
        let width = rows.to_string().len();
        let label = ui.label(NETLIST_LABEL);
        let mut select = self.select.take();
        egui::ScrollArea::both()
            .id_salt("case_text_scroll")
            .auto_shrink(false)
            .show(ui, |ui| {
                ui.horizontal_top(|ui| {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        for row in 1..=rows {
                            let number = format!("{row:>width$}");
                            let marked = marks.get(&row);
                            let color = if marked.is_some() {
                                error
                            } else {
                                ui.visuals().weak_text_color()
                            };
                            let response = ui.add(
                                egui::Label::new(
                                    egui::RichText::new(number).font(font.clone()).color(color),
                                )
                                .selectable(false),
                            );
                            if let Some(message) = marked {
                                response.on_hover_text(message);
                            }
                        }
                    });
                    let mut layouter = |ui: &egui::Ui, buf: &dyn egui::TextBuffer, _wrap: f32| {
                        let job = layout_job(buf.as_str(), &marks, &font, plain, mark);
                        ui.fonts_mut(|fonts| fonts.layout_job(job))
                    };
                    let output = egui::TextEdit::multiline(&mut text)
                        .id_salt("case_text")
                        .code_editor()
                        .margin(egui::Margin::symmetric(4, 0))
                        .desired_width(ui.available_width().max(200.0))
                        .layouter(&mut layouter)
                        .show(ui);
                    let response = (*output.response).clone().labelled_by(label.id);
                    if let Some(range) = select.take() {
                        let text_now = output.galley.text();
                        let start = text_now.get(..range.start).map_or(0, |s| s.chars().count());
                        let end = text_now
                            .get(..range.end)
                            .map_or(start, |s| s.chars().count());
                        let mut state = output.state;
                        state.cursor.set_char_range(Some(CCursorRange::two(
                            CCursor::new(start),
                            CCursor::new(end),
                        )));
                        state.store(ui.ctx(), response.id);
                        response.request_focus();
                        let rect = output
                            .galley
                            .pos_from_cursor(CCursor::new(start))
                            .translate(output.galley_pos.to_vec2());
                        ui.scroll_to_rect(rect, Some(egui::Align::Center));
                    }
                });
            });
        doc.edit(text);
    }

    fn conflict_dialog(&mut self, ui: &egui::Ui) {
        let Some(conflict) = self.doc.as_ref().and_then(CaseDoc::conflict) else {
            return;
        };
        let mut reload = false;
        let mut keep = false;
        egui::Modal::new(egui::Id::unique("case_conflict")).show(ui.ctx(), |ui| {
            ui.label(error_line(&conflict));
            ui.horizontal(|ui| {
                reload = ui.button(RELOAD_BUTTON).clicked();
                keep = ui.button(KEEP_BUTTON).clicked();
            });
        });
        let Some(doc) = self.doc.as_mut() else {
            return;
        };
        if reload {
            if let Err(error) = doc.reload() {
                self.error = Some(error);
            }
        } else if keep {
            doc.keep_mine();
        }
    }
}
