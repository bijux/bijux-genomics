use walkdir::WalkDir;

#[test]
fn environment_does_not_use_runner() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut offenders = Vec::new();
    for entry in WalkDir::new(root).max_open(10).into_iter().filter_map(Result::ok) {
        if !entry.file_type().is_file() {
            continue;
        }
        if entry.path().extension().and_then(|e| e.to_str()) != Some("rs") {
            continue;
        }
        let content = std::fs::read_to_string(entry.path())
            .unwrap_or_else(|err| panic!("read source: {err}"));
        if content.contains("bijux_dna_runner") || content.contains("Runner") {
            offenders.push(entry.path().display().to_string());
        }
    }
    assert!(
        offenders.is_empty(),
        "bijux-dna-containers must not depend on runner execution:\n{}",
        offenders.join("\n")
    );
}
