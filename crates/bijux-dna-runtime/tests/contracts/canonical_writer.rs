use walkdir::WalkDir;

#[test]
fn runtime_emits_use_canonical_json_writer() {
    let root = crate::support::crate_root("bijux-dna-runtime")
        .unwrap_or_else(|err| panic!("resolve runtime crate root: {err}"))
        .join("src");
    let mut offenders = Vec::new();
    let patterns = [
        concat!("serde_json::", "to_writer"),
        concat!("serde_json::", "to_writer_pretty"),
        concat!("serde_json::", "to_string_pretty"),
        concat!("serde_json::", "to_vec_pretty"),
        concat!("atomic_write_", "json("),
    ];
    for entry in WalkDir::new(root).max_open(10).into_iter().filter_map(Result::ok) {
        if !entry.file_type().is_file() {
            continue;
        }
        if entry.path().extension().and_then(|e| e.to_str()) != Some("rs") {
            continue;
        }
        let content = std::fs::read_to_string(entry.path())
            .unwrap_or_else(|err| panic!("read source {}: {err}", entry.path().display()));
        if patterns.iter().any(|p| content.contains(p)) {
            offenders.push(entry.path().display().to_string());
        }
    }
    assert!(
        offenders.is_empty(),
        "Runtime must use canonical JSON writer for emits.\nOffenders:\n{}",
        offenders.join("\n")
    );
}
