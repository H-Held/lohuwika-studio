// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Licence boundary of studio#003 (R4): no package of the build may come only
//! under GPL, LGPL or AGPL. `cargo deny` checks the full policy; this test
//! guards the one rule that must never break, from `cargo metadata`.

use std::process::Command;

use serde_json::Value;

/// Packages whose licence leaves no choice without GPL, LGPL or AGPL. A
/// dual licence such as `Apache-2.0 OR GPL-2.0-only` is fine: the other
/// licence is used.
fn gpl_only_packages(metadata: &Value) -> Vec<String> {
    let mut found = Vec::new();
    for package in metadata["packages"].as_array().into_iter().flatten() {
        let Some(licence) = package["license"].as_str() else {
            continue;
        };
        let cleaned = licence.replace(['(', ')'], " ").replace('/', " OR ");
        let gpl_only = cleaned
            .split(" OR ")
            .all(|choice| choice.to_ascii_uppercase().contains("GPL"));
        if gpl_only {
            found.push(format!(
                "{} {} ({licence})",
                package["name"].as_str().unwrap_or("?"),
                package["version"].as_str().unwrap_or("?")
            ));
        }
    }
    found
}

fn metadata() -> Value {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let output = Command::new(cargo)
        .args(["metadata", "--format-version", "1", "--locked"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap_or_else(|error| unreachable!("cannot run cargo metadata: {error}"));
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout)
        .unwrap_or_else(|error| unreachable!("cargo metadata gave no JSON: {error}"))
}

#[test]
fn no_gpl_dependency() {
    let metadata = metadata();
    assert!(metadata["packages"].as_array().unwrap().len() > 10);
    assert_eq!(gpl_only_packages(&metadata), Vec::<String>::new());
}

#[test]
fn no_gpl_dependency_detects_injected_package() {
    let mut metadata = metadata();
    let packages = metadata["packages"].as_array_mut().unwrap();
    for (name, licence) in [
        ("injected-gpl", "GPL-3.0-or-later"),
        ("injected-lgpl", "LGPL-2.1-only"),
        ("injected-agpl", "AGPL-3.0"),
        ("injected-and", "MIT AND GPL-2.0"),
        ("injected-old", "GPL-2.0/LGPL-2.1"),
    ] {
        packages.push(serde_json::json!({
            "name": name,
            "version": "1.0.0",
            "license": licence,
        }));
    }
    assert_eq!(
        gpl_only_packages(&metadata),
        [
            "injected-gpl 1.0.0 (GPL-3.0-or-later)",
            "injected-lgpl 1.0.0 (LGPL-2.1-only)",
            "injected-agpl 1.0.0 (AGPL-3.0)",
            "injected-and 1.0.0 (MIT AND GPL-2.0)",
            "injected-old 1.0.0 (GPL-2.0/LGPL-2.1)",
        ]
    );
}

#[test]
fn no_gpl_dependency_allows_dual_licence_with_free_choice() {
    let metadata = serde_json::json!({"packages": [
        {"name": "a", "version": "1", "license": "Apache-2.0 OR GPL-2.0-only"},
        {"name": "b", "version": "1", "license": "MIT OR Apache-2.0 OR LGPL-2.1-or-later"},
        {"name": "c", "version": "1", "license": null},
    ]});
    assert_eq!(gpl_only_packages(&metadata), Vec::<String>::new());
}
