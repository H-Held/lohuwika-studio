// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Minimal check of KiCad files before import (studio#003).
//!
//! Licence boundary: this is our own code, written for LoHuWiKa Studio. It
//! contains no KiCad code, no copy of the KiCad file grammar and no KiCad test
//! files, and it links no GPL, LGPL or AGPL crate. Studio never links KiCad.
//! It only checks balanced brackets and the first token, and reads the file
//! kind, the `version` and the title. Netlists, symbols and fields belong to
//! LoHuWiKa and `lohuwika-eda`.

use std::fmt;

/// Kind of a KiCad file, from its extension.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KicadKind {
    Schematic,
    Pcb,
    Project,
}

impl KicadKind {
    /// First token a file of this kind starts with; `None` for JSON.
    pub const fn head(self) -> Option<&'static str> {
        match self {
            Self::Schematic => Some("kicad_sch"),
            Self::Pcb => Some("kicad_pcb"),
            Self::Project => None,
        }
    }
}

impl fmt::Display for KicadKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Schematic => "KiCad schematic",
            Self::Pcb => "KiCad PCB",
            Self::Project => "KiCad project",
        })
    }
}

/// What the reader gives: nothing more.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KicadInfo {
    pub kind: KicadKind,
    /// `(version ...)` of the top list, or `meta.version` of a project.
    pub version: Option<String>,
    /// `(title_block (title "..."))` of the top list.
    pub title: Option<String>,
}

/// Checks `bytes` as a file of `kind`. `Err`: the reason, for `STU021`.
pub fn read_kicad(kind: KicadKind, bytes: &[u8]) -> Result<KicadInfo, String> {
    if bytes.is_empty() {
        return Err("file is empty".to_string());
    }
    let text = text(bytes).ok_or_else(|| "not text".to_string())?;
    match kind.head() {
        Some(head) => read_sexpr(kind, head, text),
        None => read_project(text),
    }
}

/// UTF-8 without NUL bytes, without a leading byte order mark.
fn text(bytes: &[u8]) -> Option<&str> {
    let text = std::str::from_utf8(bytes).ok()?;
    if text.contains('\0') {
        return None;
    }
    Some(text.strip_prefix('\u{feff}').unwrap_or(text))
}

fn read_project(text: &str) -> Result<KicadInfo, String> {
    let value: serde_json::Value =
        serde_json::from_str(text).map_err(|error| format!("invalid JSON: {error}"))?;
    let object = value
        .as_object()
        .ok_or_else(|| "expected a JSON object".to_string())?;
    let version = object
        .get("meta")
        .and_then(|meta| meta.get("version"))
        .map(|version| match version {
            serde_json::Value::String(text) => text.clone(),
            other => other.to_string(),
        });
    Ok(KicadInfo {
        kind: KicadKind::Project,
        version,
        title: None,
    })
}

/// One token of the S-expression text.
enum Token<'a> {
    Open,
    Close,
    Atom(&'a str),
    /// Quoted string, without the quotes; escapes are kept as written.
    Text(&'a str),
}

fn read_sexpr(kind: KicadKind, head: &str, text: &str) -> Result<KicadInfo, String> {
    let start = || format!("expected '({head}' at start");
    let mut tokens = Tokens {
        text,
        pos: 0,
        line: 1,
    };
    match tokens.next_token()? {
        Some((Token::Open, _)) => {}
        _ => return Err(start()),
    }
    match tokens.next_token()? {
        Some((Token::Atom(atom), _)) if atom == head => {}
        _ => return Err(start()),
    }
    let mut info = KicadInfo {
        kind,
        version: None,
        title: None,
    };
    // Per open list: its line and its first token (head).
    let mut lists: Vec<(usize, Option<&str>)> = vec![(1, Some(head))];
    let mut closed_top = false;
    while let Some((token, line)) = tokens.next_token()? {
        if closed_top {
            return Err(format!("unbalanced brackets at line {line}"));
        }
        match token {
            Token::Open => lists.push((line, None)),
            Token::Close => {
                lists.pop();
                closed_top = lists.is_empty();
            }
            Token::Atom(value) | Token::Text(value) => {
                let Some(last) = lists.last_mut() else {
                    return Err(format!("unbalanced brackets at line {line}"));
                };
                if last.1.is_none() {
                    last.1 = Some(value);
                    continue;
                }
                match lists.as_slice() {
                    [_, (_, Some("version"))] if info.version.is_none() => {
                        info.version = Some(value.to_string());
                    }
                    [_, (_, Some("title_block")), (_, Some("title"))] if info.title.is_none() => {
                        info.title = Some(value.to_string());
                    }
                    _ => {}
                }
            }
        }
    }
    match lists.last() {
        // The innermost list that is still open.
        Some((line, _)) => Err(format!("unbalanced brackets at line {line}")),
        None => Ok(info),
    }
}

struct Tokens<'a> {
    text: &'a str,
    pos: usize,
    line: usize,
}

impl<'a> Tokens<'a> {
    /// Next token and the line it starts on; `None` at the end.
    fn next_token(&mut self) -> Result<Option<(Token<'a>, usize)>, String> {
        let bytes = self.text.as_bytes();
        while let Some(&byte) = bytes.get(self.pos) {
            if byte == b'\n' {
                self.line += 1;
            }
            if !byte.is_ascii_whitespace() {
                break;
            }
            self.pos += 1;
        }
        let Some(&byte) = bytes.get(self.pos) else {
            return Ok(None);
        };
        let line = self.line;
        let token = match byte {
            b'(' => {
                self.pos += 1;
                Token::Open
            }
            b')' => {
                self.pos += 1;
                Token::Close
            }
            b'"' => {
                let begin = self.pos + 1;
                let mut index = begin;
                loop {
                    match bytes.get(index) {
                        None => return Err(format!("unterminated string at line {line}")),
                        Some(b'\\') => index += 2,
                        Some(b'"') => break,
                        Some(b'\n') => {
                            self.line += 1;
                            index += 1;
                        }
                        Some(_) => index += 1,
                    }
                }
                self.pos = index + 1;
                Token::Text(&self.text[begin..index])
            }
            _ => {
                let begin = self.pos;
                while let Some(&byte) = bytes.get(self.pos) {
                    if byte.is_ascii_whitespace() || matches!(byte, b'(' | b')' | b'"') {
                        break;
                    }
                    self.pos += 1;
                }
                Token::Atom(&self.text[begin..self.pos])
            }
        };
        Ok(Some((token, line)))
    }
}
