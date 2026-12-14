// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! studio#016: release archive scripts (rules of LoHuWiKa#077). The script of the
//! running system (`package.sh` on Linux, `package.ps1` on Windows) packs a
//! small git repository with the real scripts and the test binary
//! (`LOHUWIKA_STUDIO_PACKAGE_BINARY`, no cargo build inside the test).

// Whole file is test code: helpers may unwrap like the tests (clippy.toml allow-*-in-tests).
#![cfg(test)]
// macOS runs only the refusal test; the archive helpers are unused there.
#![cfg_attr(target_os = "macos", allow(dead_code))]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
const BINARY: &str = env!("CARGO_BIN_EXE_lohuwika-studio");

#[cfg(windows)]
const ASSET: &str = "lohuwika-studio-7.8.9-x86_64-pc-windows-msvc.zip";
#[cfg(not(windows))]
const ASSET: &str = "lohuwika-studio-7.8.9-x86_64-unknown-linux-gnu.tar.gz";

const FILES: [&str; 4] = ["LICENSE", "THIRD_PARTY.md", "README.md", "CHANGELOG.md"];

/// Scratch git repository with the package scripts and the files they pack.
struct Repo(PathBuf);

impl Repo {
    fn new(tag: &str) -> Self {
        let p = std::env::temp_dir().join(format!(
            "lohuwika-studio-package-{}-{tag}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(p.join("scripts")).unwrap();
        let root = Path::new(ROOT);
        for f in [
            "scripts/package.sh",
            "scripts/package.ps1",
            ".gitignore",
            ".gitattributes",
        ] {
            fs::copy(root.join(f), p.join(f)).unwrap();
        }
        fs::write(
            p.join("Cargo.toml"),
            "[workspace]\nmembers = []\n\n[workspace.package]\nversion = \"7.8.9\"\n",
        )
        .unwrap();
        for f in FILES {
            fs::write(p.join(f), format!("{f}\n")).unwrap();
        }
        let r = Self(p);
        r.git(&["init", "-q"]);
        r.git(&["add", "-A"]);
        r.git(&["commit", "-q", "-m", "t"]);
        r
    }

    fn git(&self, args: &[&str]) {
        let out = Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
            .args(["-c", "commit.gpgsign=false", "-c", "tag.gpgsign=false"])
            .args(args)
            .current_dir(&self.0)
            .env("GIT_COMMITTER_DATE", "2026-01-02T03:04:05Z")
            .env("GIT_AUTHOR_DATE", "2026-01-02T03:04:05Z")
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }

    fn package(&self) -> Output {
        let mut c = if cfg!(windows) {
            let mut c = Command::new("powershell");
            c.args([
                "-NoProfile",
                "-ExecutionPolicy",
                "Bypass",
                "-File",
                "scripts/package.ps1",
            ]);
            c
        } else {
            let mut c = Command::new("bash");
            c.arg("scripts/package.sh");
            c
        };
        c.current_dir(&self.0)
            .env("LOHUWIKA_STUDIO_PACKAGE_BINARY", BINARY)
            .output()
            .unwrap()
    }

    fn dist(&self, name: &str) -> PathBuf {
        self.0.join("dist").join(name)
    }
}

impl Drop for Repo {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn ok(out: &Output) {
    assert!(
        out.status.success(),
        "package failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// SHA-256 of a file by the system tool.
fn sha256(path: &Path) -> String {
    let out = if cfg!(windows) {
        Command::new("powershell")
            .args(["-NoProfile", "-Command"])
            .arg(format!(
                "$s = [IO.File]::OpenRead('{}'); \
                 -join ([Security.Cryptography.SHA256]::Create().ComputeHash($s) | \
                 ForEach-Object {{ $_.ToString('x2') }}); $s.Dispose()",
                path.display()
            ))
            .output()
    } else {
        Command::new("sha256sum").arg(path).output()
    }
    .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    text.split_whitespace().next().unwrap_or("").to_owned()
}

/// Unpacks the archive into `dir` with the system tool.
fn unpack(archive: &Path, dir: &Path) {
    fs::create_dir_all(dir).unwrap();
    let status = if cfg!(windows) {
        Command::new("powershell")
            .args(["-NoProfile", "-Command"])
            .arg(format!(
                "Add-Type -AssemblyName System.IO.Compression.FileSystem; \
                 [IO.Compression.ZipFile]::ExtractToDirectory('{}', '{}')",
                archive.display(),
                dir.display()
            ))
            .status()
    } else {
        Command::new("tar")
            .arg("-xzf")
            .arg(archive)
            .arg("-C")
            .arg(dir)
            .status()
    }
    .unwrap();
    assert!(status.success());
}

/// Names of all files below `dir`, relative, sorted.
fn listing(dir: &Path) -> Vec<String> {
    fn walk(dir: &Path, prefix: &str, out: &mut Vec<String>) {
        for e in fs::read_dir(dir).unwrap().flatten() {
            let name = format!("{prefix}{}", e.file_name().to_string_lossy());
            if e.path().is_dir() {
                walk(&e.path(), &format!("{name}/"), out);
            } else {
                out.push(name);
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, "", &mut out);
    out.sort();
    out
}

#[test]
#[cfg(any(target_os = "linux", windows))]
fn c1_c3_archive_contents_and_checksum() {
    let r = Repo::new("c1");
    let out = r.package();
    ok(&out);
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        format!("dist/{ASSET}")
    );
    let archive = r.dist(ASSET);
    let sums = fs::read_to_string(r.dist("SHA256SUMS")).unwrap();
    assert_eq!(sums, format!("{}  {ASSET}\n", sha256(&archive)));
    let dir = r.0.join("unpacked");
    unpack(&archive, &dir);
    let top = ASSET.trim_end_matches(".zip").trim_end_matches(".tar.gz");
    let exe = if cfg!(windows) {
        "lohuwika-studio.exe"
    } else {
        "lohuwika-studio"
    };
    let mut expected: Vec<String> = FILES
        .iter()
        .chain([&exe])
        .map(|f| format!("{top}/{f}"))
        .collect();
    expected.sort();
    assert_eq!(listing(&dir), expected, "only the listed files");
    for f in FILES {
        let text = fs::read_to_string(dir.join(top).join(f)).unwrap();
        assert_eq!(text.trim(), f);
    }
    assert_eq!(
        fs::read(dir.join(top).join(exe)).unwrap(),
        fs::read(BINARY).unwrap(),
        "binary unchanged"
    );
}

#[test]
#[cfg(any(target_os = "linux", windows))]
fn c2_dirty_tree_stops_and_writes_nothing() {
    let r = Repo::new("c2");
    fs::write(r.0.join("README.md"), "changed\n").unwrap();
    let out = r.package();
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        String::from_utf8_lossy(&out.stderr).trim_end(),
        "package: working tree not clean"
    );
    assert!(!r.0.join("dist").exists());
}

#[test]
#[cfg(any(target_os = "linux", windows))]
fn c4_changed_byte_no_longer_matches() {
    let r = Repo::new("c4");
    ok(&r.package());
    let archive = r.dist(ASSET);
    let sums = fs::read_to_string(r.dist("SHA256SUMS")).unwrap();
    assert!(sums.starts_with(&sha256(&archive)));
    let mut bytes = fs::read(&archive).unwrap();
    bytes[100] ^= 0xff;
    fs::write(&archive, bytes).unwrap();
    assert!(!sums.starts_with(&sha256(&archive)));
}

#[test]
#[cfg(any(target_os = "linux", windows))]
fn c5_same_commit_gives_same_bytes_and_one_sum_line() {
    let r = Repo::new("c5");
    ok(&r.package());
    let first = fs::read(r.dist(ASSET)).unwrap();
    // Line of another archive stays; own line is replaced, not doubled.
    let other = "0000  lohuwika-7.8.9-other.zip\n";
    let sums = fs::read_to_string(r.dist("SHA256SUMS")).unwrap();
    fs::write(r.dist("SHA256SUMS"), format!("{sums}{other}")).unwrap();
    ok(&r.package());
    assert_eq!(fs::read(r.dist(ASSET)).unwrap(), first);
    let sums = fs::read_to_string(r.dist("SHA256SUMS")).unwrap();
    assert_eq!(sums.matches(ASSET).count(), 1);
    assert!(sums.contains(other), "{sums}");
}

#[test]
#[cfg(any(target_os = "linux", windows))]
fn c6_extra_commit_changes_the_archive() {
    let r = Repo::new("c6");
    ok(&r.package());
    let first = fs::read(r.dist(ASSET)).unwrap();
    fs::write(r.0.join("CHANGELOG.md"), "CHANGELOG.md\nmore\n").unwrap();
    r.git(&["commit", "-q", "-am", "more"]);
    ok(&r.package());
    assert_ne!(fs::read(r.dist(ASSET)).unwrap(), first);
}

#[test]
#[cfg(any(target_os = "linux", windows))]
fn missing_file_stops() {
    let r = Repo::new("missing");
    r.git(&["rm", "-q", "THIRD_PARTY.md"]);
    r.git(&["commit", "-q", "-m", "no third party"]);
    let out = r.package();
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        String::from_utf8_lossy(&out.stderr).trim_end(),
        "package: THIRD_PARTY.md missing"
    );
    assert!(!r.dist(ASSET).exists());
}

#[test]
#[cfg(any(target_os = "linux", windows))]
fn tag_must_match_the_version() {
    let r = Repo::new("tag");
    r.git(&["tag", "v9.9.9"]);
    let out = r.package();
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        String::from_utf8_lossy(&out.stderr).trim_end(),
        "package: tag v9.9.9 does not match Cargo.toml 7.8.9"
    );
    assert!(!r.0.join("dist").exists());
}

#[test]
#[cfg(target_os = "macos")]
fn macos_is_refused_and_writes_nothing() {
    // R1: archives for Linux x86_64 and Windows x86_64 only.
    let r = Repo::new("mac");
    let out = r.package();
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        String::from_utf8_lossy(&out.stderr).trim_end(),
        "package: only Linux x86_64 is supported"
    );
    assert!(!r.0.join("dist").exists());
}

/// Download page of LoHuWiKa that the README must link to.
const LOHUWIKA_DOWNLOAD: &str = "https://github.com/H-Held/lohuwika/releases";

/// Problems of the README: relative links to missing files, and a missing
/// link to the LoHuWiKa download or to the engine settings.
fn readme_problems(text: &str, base: &Path) -> Vec<String> {
    let mut problems = Vec::new();
    for part in text.split("](").skip(1) {
        let Some(end) = part.find(')') else { continue };
        let target = &part[..end];
        if target.starts_with("http") || target.starts_with('#') {
            continue;
        }
        let file = target.split('#').next().unwrap_or("");
        if !base.join(file).exists() {
            problems.push(format!("missing {target}"));
        }
    }
    if !text.contains(&format!("]({LOHUWIKA_DOWNLOAD})")) {
        problems.push(format!("no link to {LOHUWIKA_DOWNLOAD}"));
    }
    for need in ["LOHUWIKA_BIN", "lohuwika_path", "PATH"] {
        if !text.contains(need) {
            problems.push(format!("does not name {need}"));
        }
    }
    problems
}

#[test]
fn c7_readme_links_lohuwika_download_and_settings() {
    let root = Path::new(ROOT);
    let text = fs::read_to_string(root.join("README.md")).unwrap();
    assert_eq!(readme_problems(&text, root), Vec::<String>::new());
}

#[test]
fn c8_broken_readme_link_is_found() {
    let root = Path::new(ROOT);
    let text = fs::read_to_string(root.join("README.md")).unwrap();
    let broken = format!(
        "{}\n[x](missing/file.md)\n",
        text.replace(LOHUWIKA_DOWNLOAD, "https://example.invalid/x")
    );
    assert_eq!(
        readme_problems(&broken, root),
        [
            "missing missing/file.md".to_string(),
            format!("no link to {LOHUWIKA_DOWNLOAD}")
        ]
    );
}
