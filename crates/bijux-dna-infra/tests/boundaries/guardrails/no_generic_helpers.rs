use std::path::PathBuf;

use regex::Regex;
use walkdir::WalkDir;

const DISALLOWED_PREFIXES: &[&str] = &["normalize_", "sanitize_", "clean_", "helper_", "util_"];
const ALLOWLIST: &[&str] = &["normalize_run_base_dir"];

#[test]
fn infra_does_not_expose_generic_helpers() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
    let re = Regex::new(r"pub\s+fn\s+([a-zA-Z0-9_]+)")
        .unwrap_or_else(|err| panic!("compile regex: {err}"));
    let mut offenders = Vec::new();

    for entry in WalkDir::new(&root).max_open(10) {
        let Ok(entry) = entry else { continue };
        if !entry.file_type().is_file() {
            continue;
        }
        if entry.path().extension().and_then(|ext| ext.to_str()) != Some("rs") {
            continue;
        }
        let content = std::fs::read_to_string(entry.path())
            .unwrap_or_else(|err| panic!("read source {}: {err}", entry.path().display()));
        for cap in re.captures_iter(&content) {
            let name = cap.get(1).map_or("", |m| m.as_str());
            if ALLOWLIST.contains(&name) {
                continue;
            }
            if DISALLOWED_PREFIXES.iter().any(|prefix| name.starts_with(prefix)) {
                offenders.push(format!("{} ({})", entry.path().display(), name));
            }
        }
    }

    assert!(
        offenders.is_empty(),
        "infra must not expose generic helper-style APIs.\nOffenders:\n{}",
        offenders.join("\n")
    );
}

#[test]
fn infra_retry_policy_does_not_execute_delays_or_operations() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
    let production = WalkDir::new(&root)
        .max_open(10)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_file())
        .filter(|entry| entry.path().extension().and_then(|ext| ext.to_str()) == Some("rs"))
        .map(|entry| {
            std::fs::read_to_string(entry.path())
                .unwrap_or_else(|err| panic!("read source {}: {err}", entry.path().display()))
        })
        .collect::<Vec<_>>()
        .join("\n");

    for forbidden in ["thread::sleep", "std::thread::sleep", "retry_with("] {
        assert!(
            !production.contains(forbidden),
            "infra production source must not execute retry delays or operations: {forbidden}"
        );
    }
}
