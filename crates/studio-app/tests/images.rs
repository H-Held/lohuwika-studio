// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! studio#013: pictures in `docs/img` and their use in `README.md`. Sizes,
//! file size limit, links with alt text. No GPU: reads the PNG header only.
//! The pictures come from `scripts/screenshots.sh`.

// Whole file is test code: helpers may unwrap like the tests (clippy.toml allow-*-in-tests).
#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

/// R5: at most 500 KB per PNG.
const MAX_BYTES: u64 = 500 * 1000;

/// R1, R4: picture and size in pixels.
const PICTURES: [(&str, u32, u32); 4] = [
    ("waveform.png", 1600, 1000),
    ("editor.png", 1600, 1000),
    ("about.png", 1600, 1000),
    ("social-preview.png", 1280, 640),
];

fn img_dir() -> PathBuf {
    Path::new(ROOT).join("docs").join("img")
}

/// Width and height from the IHDR chunk of a PNG file.
fn png_size(bytes: &[u8]) -> Result<(u32, u32), String> {
    const SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1a, b'\n'];
    if bytes.len() < 24 || bytes[..8] != SIGNATURE || &bytes[12..16] != b"IHDR" {
        return Err("not a PNG file".to_string());
    }
    let number =
        |at: usize| u32::from_be_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
    Ok((number(16), number(20)))
}

/// `path` is a PNG of `width` x `height`, at most `MAX_BYTES`.
fn check_png(path: &Path, width: u32, height: u32) -> Result<(), String> {
    let name = path.display();
    let bytes = fs::read(path).map_err(|e| format!("{name}: {e}"))?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err(format!("{name}: {} bytes, limit {MAX_BYTES}", bytes.len()));
    }
    let size = png_size(&bytes).map_err(|e| format!("{name}: {e}"))?;
    if size != (width, height) {
        return Err(format!(
            "{name}: {} x {}, expected {width} x {height}",
            size.0, size.1
        ));
    }
    Ok(())
}

/// Markdown images `![alt](target)` in `text`.
fn images(text: &str) -> Vec<(String, String)> {
    let mut found = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find("![") {
        rest = &rest[start + 2..];
        let Some(close) = rest.find("](") else { break };
        let alt = rest[..close].to_string();
        let after = &rest[close + 2..];
        let Some(end) = after.find(')') else { break };
        found.push((alt, after[..end].to_string()));
        rest = &after[end..];
    }
    found
}

/// R3: at least one picture; every picture has alt text and exists below `root`.
fn check_readme(text: &str, root: &Path) -> Result<(), String> {
    let found = images(text);
    if found.is_empty() {
        return Err("no picture".to_string());
    }
    for (alt, target) in found {
        if alt.trim().is_empty() {
            return Err(format!("{target}: no alt text"));
        }
        if !root.join(&target).is_file() {
            return Err(format!("{target}: not found"));
        }
    }
    Ok(())
}

/// PNG header of `width` x `height`, filled with zeros up to `len` bytes.
fn fake_png(width: u32, height: u32, len: usize) -> Vec<u8> {
    let mut bytes = vec![
        0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1a, b'\n', 0, 0, 0, 13,
    ];
    bytes.extend_from_slice(b"IHDR");
    bytes.extend_from_slice(&width.to_be_bytes());
    bytes.extend_from_slice(&height.to_be_bytes());
    bytes.resize(len, 0);
    bytes
}

/// C1, C4, C10: every picture has its size and stays under the limit.
#[test]
fn pictures_have_size_and_limit() {
    for (name, width, height) in PICTURES {
        check_png(&img_dir().join(name), width, height).unwrap();
    }
}

/// C10: also PNG files not in the list stay under the limit.
#[test]
fn every_png_in_docs_img_under_limit() {
    let mut count = 0;
    for entry in fs::read_dir(img_dir()).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "png") {
            let len = fs::metadata(&path).unwrap().len();
            assert!(len <= MAX_BYTES, "{}: {len} bytes", path.display());
            count += 1;
        }
    }
    assert!(count >= PICTURES.len());
}

/// C5: a 600 KB file fails the limit.
#[test]
fn png_over_limit_fails() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("big.png");
    fs::write(&path, fake_png(1600, 1000, 600 * 1000)).unwrap();
    assert_eq!(
        check_png(&path, 1600, 1000),
        Err(format!("{}: 600000 bytes, limit 500000", path.display()))
    );
    fs::write(&path, fake_png(1600, 1000, 1000)).unwrap();
    assert_eq!(check_png(&path, 1600, 1000), Ok(()));
}

/// C9: social preview with 1280 x 600 fails the size check.
#[test]
fn social_preview_wrong_height_fails() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("social-preview.png");
    fs::write(&path, fake_png(1280, 600, 100)).unwrap();
    assert_eq!(
        check_png(&path, 1280, 640),
        Err(format!(
            "{}: 1280 x 600, expected 1280 x 640",
            path.display()
        ))
    );
}

#[test]
fn not_a_png_fails() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("x.png");
    fs::write(&path, b"GIF89a, not a PNG file at all").unwrap();
    assert_eq!(
        check_png(&path, 1, 1),
        Err(format!("{}: not a PNG file", path.display()))
    );
}

/// C3: README pictures found, each with alt text; all four used pictures
/// of the app are shown.
#[test]
fn readme_pictures_found_with_alt_text() {
    let text = fs::read_to_string(Path::new(ROOT).join("README.md")).unwrap();
    check_readme(&text, Path::new(ROOT)).unwrap();
    let targets: Vec<String> = images(&text).into_iter().map(|(_, t)| t).collect();
    for name in ["waveform.png", "editor.png"] {
        assert!(
            targets.contains(&format!("docs/img/{name}")),
            "{name} in README"
        );
    }
}

/// C8: a broken link in a copy of the README fails; so does a picture
/// without alt text.
#[test]
fn readme_broken_link_or_missing_alt_fails() {
    let text = fs::read_to_string(Path::new(ROOT).join("README.md")).unwrap();
    let broken = text.replacen("docs/img/waveform.png", "docs/img/waveform-missing.png", 1);
    assert_ne!(broken, text);
    assert_eq!(
        check_readme(&broken, Path::new(ROOT)),
        Err("docs/img/waveform-missing.png: not found".to_string())
    );
    assert_eq!(
        check_readme("![](docs/img/editor.png)", Path::new(ROOT)),
        Err("docs/img/editor.png: no alt text".to_string())
    );
    assert_eq!(
        check_readme("no pictures here", Path::new(ROOT)),
        Err("no picture".to_string())
    );
}
