#![allow(non_snake_case)]
use std::path::Path;

#[test]
fn policy__contracts__cli_runtime_dependency_policy__cli_has_no_sql_or_process_dependencies() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("workspace root");
    let manifest_path = root.join("crates/bijux-dna/Cargo.toml");
    let manifest =
        std::fs::read_to_string(&manifest_path).expect("read crates/bijux-dna/Cargo.toml");

    for forbidden in ["rusqlite", "tokio-process", "tokio ="] {
        bijux_dna_policies::policy_assert!(
            !manifest.contains(forbidden),
            "cli manifest must not depend on {forbidden}: {}",
            manifest_path.display()
        );
    }
}

#[test]
fn policy__contracts__cli_runtime_dependency_policy__cli_source_does_not_spawn_processes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("workspace root");
    let src = root.join("crates/bijux-dna/src");
    let mut offenders = Vec::new();

    for entry in walkdir::WalkDir::new(&src).max_open(10).into_iter().filter_map(Result::ok) {
        if !entry.file_type().is_file() {
            continue;
        }
        if entry.path().extension().and_then(|ext| ext.to_str()) != Some("rs") {
            continue;
        }
        let content = std::fs::read_to_string(entry.path()).expect("read cli source");
        if production_spawns_processes(&content) {
            offenders.push(entry.path().display().to_string());
        }
    }

    bijux_dna_policies::policy_assert!(
        offenders.is_empty(),
        "cli source must not spawn processes directly (move behind api/runtime):\n{}",
        offenders.join("\n")
    );
}

fn production_spawns_processes(source: &str) -> bool {
    let production = bijux_dna_testkit::workspace_support::strip_rust_test_modules(source);
    ["std::process::Command", "tokio::process::Command", "Command::new("]
        .iter()
        .any(|needle| production.contains(needle))
}

#[test]
fn policy__contracts__cli_runtime_dependency_policy__test_gates_preserve_production_effect_refusal()
{
    let command = "use std::process::Command; fn execute() { Command::new(\"git\"); }";
    assert!(production_spawns_processes(command));
    assert!(!production_spawns_processes(&format!("#![cfg(test)]\n{command}")));
    assert!(!production_spawns_processes(&format!(
        "pub fn route() {{}}\n#[cfg(test)]\nmod contracts {{ {command} }}"
    )));
    assert!(production_spawns_processes(&format!(
        "{command}\n#[cfg(test)]\nmod contracts {{ fn fixture() {{}} }}"
    )));
}

#[test]
fn policy__contracts__cli_runtime_dependency_policy__literal_and_comment_gates_cannot_hide_process_effects(
) {
    for marker in [
        "// #![cfg(test)]",
        "const EXAMPLE: &str = \"#![cfg(test)]\";",
        "const EXAMPLE: &str = r#\"\n#![cfg(test)]\n\"#;",
    ] {
        for command in ["std::process::Command", "tokio::process::Command", "Command::new(\"git\")"]
        {
            assert!(production_spawns_processes(&format!(
                "{marker}\nfn execute() {{ {command}; }}"
            )));
        }
    }
}
