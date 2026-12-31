// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

// Whole file is test code: helpers may unwrap like the tests (clippy.toml allow-*-in-tests).
#![cfg(test)]

//! Examples of LoHuWiKa (studio#011): list, project copy, firmware.

use std::fs;
use std::path::{Path, PathBuf};

use studio_core::{
    CaseFirmware, Error, Example, PROJECT_FILE, copy_example, example_firmware, find_examples,
    list_examples, read_case_firmware,
};
use tempfile::TempDir;

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// LoHuWiKa package: program, library file and examples.
fn package() -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    let file = |name: &str, text: &str| write(&dir.path().join(name), text);
    file("lohuwika", "program");
    file("library/spice/surge.lib", "* surge\n");
    file("examples/README.md", "# Examples\n");
    file("examples/esp32-demo/circuit.cir", "demo\n.end\n");
    file("examples/esp32-demo/cosim.toml", "[[endpoint]]\n");
    file("examples/esp32-demo/README.md", "# ESP32-S3 demo board\n");
    file("examples/buck/README.md", "text\n\n# Buck 12 V\n");
    file(
        "examples/buck/circuit.cir",
        "buck\n.include parts.inc\n.INCLUDE \"../../library/spice/surge.lib\"\n.include ../none.lib\n",
    );
    file("examples/buck/parts.inc", "R1 a b 1\n");
    file("examples/buck/data/a/b.csv", "1,2\n");
    file("examples/fan/board.cir", "fan\n");
    file(
        "examples/fan/fan.lohuwika.toml",
        "netlist = \"board.cir\"\n",
    );
    file("examples/ci/selftest.sh", "no netlist\n");
    dir
}

/// Every file below `dir` with its bytes.
fn files(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    fn walk(dir: &Path, root: &Path, out: &mut Vec<(PathBuf, Vec<u8>)>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(&path, root, out);
            } else {
                let name = path.strip_prefix(root).unwrap().to_path_buf();
                out.push((name, fs::read(&path).unwrap()));
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, dir, &mut out);
    out.sort();
    out
}

fn names(dir: &Path) -> Vec<String> {
    let name = |p: &PathBuf| p.to_string_lossy().replace('\\', "/");
    files(dir).iter().map(|(p, _)| name(p)).collect()
}

fn example(package: &TempDir, folder: &str) -> Example {
    let list = list_examples(&package.path().join("examples"));
    list.into_iter().find(|e| e.folder == folder).unwrap()
}

/// R1: folders with a netlist, with their names; the heading of the README
/// or the folder.
#[test]
fn lists_folders_with_a_netlist() {
    let package = package();
    let list = find_examples(Some(&package.path().join("lohuwika")), None, None).unwrap();
    let labels: Vec<(&str, &str)> = list
        .iter()
        .map(|e| (e.folder.as_str(), e.label.as_str()))
        .collect();
    assert_eq!(
        labels,
        [
            ("buck", "Buck 12 V"),
            ("esp32-demo", "ESP32-S3 demo"),
            ("fan", "fan")
        ]
    );
}

/// `target/release` of a checkout: its own `examples` folder has no netlist,
/// the one of the checkout counts.
#[test]
fn finds_the_examples_of_a_checkout() {
    let package = package();
    let bin = package.path().join("target").join("release");
    write(&bin.join("lohuwika"), "program");
    write(&bin.join("examples").join("built"), "x");
    let list = find_examples(None, Some(bin.join("lohuwika").as_os_str()), None).unwrap();
    assert_eq!(list.len(), 3);
}

/// C10: no examples next to the program.
#[test]
fn no_examples_stu100() {
    let dir = tempfile::tempdir().unwrap();
    let program = dir.path().join("a").join("b").join("c").join("lohuwika");
    write(&program, "program");
    let error = find_examples(Some(&program), None, None).unwrap_err();
    assert_eq!(error.code(), "STU100");
    let path = program.with_file_name("examples");
    assert_eq!(
        error.to_string(),
        format!("examples not found next to lohuwika ({})", path.display())
    );
    let error = find_examples(None, None, None).unwrap_err();
    assert_eq!(
        error.to_string(),
        "examples not found next to lohuwika (examples)"
    );
}

/// C1: the copy is a project; the originals stay byte for byte. A second copy
/// gets a number.
#[test]
fn copy_leaves_the_original() {
    let package = package();
    let before = files(package.path());
    let user = tempfile::tempdir().unwrap();
    let demo = example(&package, "esp32-demo");
    let project = copy_example(&demo, user.path(), None).unwrap();
    assert_eq!(project.dir(), user.path().join("esp32-demo"));
    assert_eq!(project.name(), "esp32-demo");
    assert_eq!(
        names(project.dir()),
        ["README.md", "cases/circuit.cir", "cosim.toml", PROJECT_FILE]
    );
    let second = copy_example(&demo, user.path(), None).unwrap();
    assert_eq!(second.name(), "esp32-demo 2");
    assert_eq!(files(package.path()), before);
}

/// Includes: inside the example next to the case, outside in `libraries/`.
/// Folders and an unknown include stay as they are.
#[test]
fn copy_takes_the_includes() {
    let package = package();
    let user = tempfile::tempdir().unwrap();
    let project = copy_example(&example(&package, "buck"), user.path(), None).unwrap();
    assert_eq!(
        names(project.dir()),
        [
            "README.md",
            "cases/circuit.cir",
            "cases/parts.inc",
            "data/a/b.csv",
            "libraries/surge.lib",
            PROJECT_FILE
        ]
    );
    assert_eq!(
        fs::read_to_string(project.dir().join("cases").join("circuit.cir")).unwrap(),
        "buck\n.include parts.inc\n.INCLUDE \"../libraries/surge.lib\"\n.include ../none.lib\n"
    );
    // No firmware for an example without it.
    assert_eq!(read_case_firmware(project.dir(), "circuit.cir"), Ok(None));
}

/// An example with a LoHuWiKa project file keeps the netlist next to it too.
#[test]
fn copy_of_a_lohuwika_project() {
    let package = package();
    let user = tempfile::tempdir().unwrap();
    let project = copy_example(&example(&package, "fan"), user.path(), None).unwrap();
    assert_eq!(
        names(project.dir()),
        [
            "board.cir",
            "cases/board.cir",
            "fan.lohuwika.toml",
            PROJECT_FILE
        ]
    );
}

/// An example that is gone, a target folder that is not there: an error, and
/// nothing is left.
#[test]
fn copy_errors_leave_nothing() {
    let package = package();
    let user = tempfile::tempdir().unwrap();
    let demo = example(&package, "esp32-demo");
    let missing = user.path().join("none");
    let error = copy_example(&demo, &missing, None).unwrap_err();
    assert_eq!(error.code(), "STU014");
    fs::remove_dir_all(&demo.dir).unwrap();
    let error = copy_example(&demo, user.path(), None).unwrap_err();
    assert_eq!(error.code(), "STU102");
    let start = format!("example {} cannot be read: ", demo.dir.display());
    assert!(error.to_string().starts_with(&start), "{error}");
    assert!(names(user.path()).is_empty());
    assert_eq!(fs::read_dir(user.path()).unwrap().count(), 0);
}

fn setting(project: &Path) -> CaseFirmware {
    read_case_firmware(project, "circuit.cir").unwrap().unwrap()
}

/// C2: the firmware of the emu package, and of a checkout.
#[test]
fn firmware_of_the_emu_package() {
    let package = package();
    let user = tempfile::tempdir().unwrap();
    let demo = example(&package, "esp32-demo");
    let emu = tempfile::tempdir().unwrap();
    let program = emu.path().join("lohuwika-emu");
    write(&program, "program");
    let image = emu.path().join("examples").join("esp32s3").join("demo.bin");
    write(&image, "image");
    let project = copy_example(&demo, user.path(), Some(&program)).unwrap();
    let firmware = setting(project.dir());
    assert_eq!(
        firmware,
        CaseFirmware {
            file: image,
            target: "esp32s3".to_string(),
            pins: Some(PathBuf::from("cosim.toml")),
        }
    );
    let checkout = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(checkout.path()).unwrap();
    let program = root.join("target").join("release").join("lohuwika-emu");
    write(&program, "program");
    let image = root.join("downloads/examples/esp32s3/demo.bin");
    write(&image, "image");
    let project = copy_example(&demo, user.path(), Some(&program)).unwrap();
    assert!(setting(project.dir()).file.is_file());
}

/// C11: no firmware in the package: `STU101`; found once it is there. Without
/// lohuwika-emu and for other firmware nothing changes.
#[test]
fn firmware_missing_stu101() {
    let package = package();
    let user = tempfile::tempdir().unwrap();
    let project = copy_example(&example(&package, "esp32-demo"), user.path(), None).unwrap();
    let firmware = setting(project.dir()).resolved(project.dir());
    assert_eq!(
        example_firmware(firmware.clone(), None),
        Ok(firmware.clone())
    );
    let emu = tempfile::tempdir().unwrap();
    let program = emu.path().join("lohuwika-emu");
    write(&program, "program");
    let image = emu.path().join("examples").join("esp32s3").join("demo.bin");
    let error = example_firmware(firmware.clone(), Some(&program)).unwrap_err();
    assert_eq!(
        error,
        Error::ExampleFirmwareMissing {
            file: image.clone()
        }
    );
    assert_eq!(error.code(), "STU101");
    assert_eq!(
        error.to_string(),
        format!(
            "example firmware {} not found; install lohuwika-emu with examples",
            image.display()
        )
    );
    write(&image, "image");
    let found = example_firmware(firmware.clone(), Some(&program)).unwrap();
    assert_eq!(
        found,
        CaseFirmware {
            file: image,
            ..firmware.clone()
        }
    );
    let own = CaseFirmware {
        file: project.dir().join("own.bin"),
        ..firmware
    };
    assert_eq!(example_firmware(own.clone(), Some(&program)), Ok(own));
}

/// A setting that names an existing image stays, also when another
/// lohuwika-emu has its own one or none.
#[test]
fn existing_firmware_stays() {
    let dir = tempfile::tempdir().unwrap();
    let image = |folder: &str| {
        let folder = dir.path().join(folder).join("examples").join("esp32s3");
        folder.join("demo.bin")
    };
    write(&image("old"), "old");
    let program = dir.path().join("new").join("lohuwika-emu");
    write(&program, "program");
    let firmware = CaseFirmware {
        file: image("old"),
        target: "esp32s3".to_string(),
        pins: None,
    };
    for _ in 0..2 {
        assert_eq!(
            example_firmware(firmware.clone(), Some(&program)),
            Ok(firmware.clone())
        );
        write(&image("new"), "new");
    }
}
