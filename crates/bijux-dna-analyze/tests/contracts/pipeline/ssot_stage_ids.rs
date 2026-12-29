use std::collections::HashSet;
use std::path::Path;

fn extract_string_literals(contents: &str) -> Vec<String> {
    let mut literals = Vec::new();
    let mut in_string = false;
    let mut current = String::new();
    let mut chars = contents.chars().peekable();
    while let Some(ch) = chars.next() {
        if in_string {
            if ch == '\\' {
                if let Some(next) = chars.next() {
                    current.push(next);
                }
                continue;
            }
            if ch == '"' {
                in_string = false;
                literals.push(current.clone());
                current.clear();
            } else {
                current.push(ch);
            }
        } else if ch == '"' {
            in_string = true;
        }
    }
    literals
}

fn is_stage_id_literal(value: &str) -> bool {
    let parts: Vec<&str> = value.split('.').collect();
    matches!(parts.as_slice(), [prefix, _] if *prefix == "fastq" || *prefix == "bam")
}

#[test]
fn analyze_stage_id_literals_match_domain_catalogs() {
    let mut allowed = HashSet::new();
    for stage in bijux_dna_domain_fastq::stages::ids::STAGES {
        allowed.insert(stage.as_str().to_string());
    }
    for stage in bijux_dna_domain_bam::BamStage::all() {
        allowed.insert(stage.as_str().to_string());
    }

    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut offenders = Vec::new();
    for entry in walkdir::WalkDir::new(&root)
        .max_open(10)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "rs"))
    {
        let contents = std::fs::read_to_string(entry.path())
            .unwrap_or_else(|err| panic!("read source {}: {err}", entry.path().display()));
        for literal in extract_string_literals(&contents) {
            if is_stage_id_literal(&literal) && !allowed.contains(&literal) {
                offenders.push(format!(
                    "{}: unowned stage id literal {}",
                    entry.path().display(),
                    literal
                ));
            }
        }
    }

    assert!(
        offenders.is_empty(),
        "analyze must use canonical stage ids only:\n{}",
        offenders.join("\n")
    );
}
