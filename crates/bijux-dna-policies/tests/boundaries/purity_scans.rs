#![allow(non_snake_case)]
#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use regex::Regex;
use walkdir::WalkDir;

fn repo_root() -> PathBuf {
    bijux_dna_testkit::workspace_root_from_manifest(env!("CARGO_MANIFEST_DIR"))
}

fn collect_rs_files(root: &Path) -> Vec<PathBuf> {
    WalkDir::new(root)
        .max_open(10)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_file())
        .filter(|entry| entry.path().extension().and_then(|ext| ext.to_str()) == Some("rs"))
        .map(|entry| entry.path().to_path_buf())
        .collect()
}

fn contains_tool_id_token(content: &str, tool_id: &str) -> bool {
    let pattern = format!(r"(^|[^a-z0-9_]){}([^a-z0-9_]|$)", regex::escape(tool_id));
    Regex::new(&pattern)
        .unwrap_or_else(|err| panic!("compile tool-id token matcher `{pattern}`: {err}"))
        .is_match(content)
}

fn production_tool_roster_hit_count(content: &str, roster_tokens: &[&str]) -> usize {
    let production = bijux_dna_testkit::workspace_support::strip_rust_test_modules(content);
    roster_tokens.iter().filter(|token| production.contains(*token)).count()
}

fn production_builds_execution_step(content: &str) -> bool {
    let production = bijux_dna_testkit::workspace_support::strip_rust_test_modules(content);
    production.contains("ExecutionStep {")
        && (production.contains("command:") || production.contains("image:"))
}

#[test]
fn policy__boundaries__purity_scans__engine_has_no_domain_strings() {
    let root = repo_root();
    let mut offenders = Vec::new();
    let needles = [
        "fastq",
        "bam",
        "stage_specs",
        "stage_registry",
        "stage_plan",
        "stage_plugin",
        "tool_registry",
    ];
    for file in collect_rs_files(&root.join("crates/bijux-dna-engine/src")) {
        let content = bijux_dna_testkit::workspace_support::strip_rust_test_modules(
            &std::fs::read_to_string(&file).expect("read source"),
        );
        if needles.iter().any(|needle| content.contains(needle)) {
            offenders.push(file.display().to_string());
        }
    }
    bijux_dna_policies::policy_assert!(
        offenders.is_empty(),
        "bijux-dna-engine must not reference domain/stage strings:\n{}",
        offenders.join("\n")
    );
}

#[test]
fn policy__boundaries__purity_scans__runner_has_no_domain_strings() {
    let root = repo_root();
    let mut offenders = Vec::new();
    let needles = [
        "fastq",
        "bam",
        "stage_specs",
        "stage_registry",
        "stage_plan",
        "stage_plugin",
        "tool_registry",
    ];
    for file in collect_rs_files(&root.join("crates/bijux-dna-runner/src")) {
        let content = bijux_dna_testkit::workspace_support::strip_rust_test_modules(
            &std::fs::read_to_string(&file).expect("read source"),
        );
        if needles.iter().any(|needle| content.contains(needle)) {
            offenders.push(file.display().to_string());
        }
    }
    bijux_dna_policies::policy_assert!(
        offenders.is_empty(),
        "bijux-dna-runner must not reference domain/stage strings:\n{}",
        offenders.join("\n")
    );
}

#[test]
fn policy__boundaries__purity_scans__core_execution_contract_has_no_stage_contract_imports() {
    let root = repo_root();
    let mut offenders = Vec::new();
    for file in collect_rs_files(&root.join("crates/bijux-dna-core/src/contract/execution")) {
        let content = std::fs::read_to_string(&file).expect("read source");
        if content.contains("bijux_dna_stage_contract") {
            offenders.push(file.display().to_string());
        }
    }
    bijux_dna_policies::policy_assert!(
        offenders.is_empty(),
        "bijux-dna-core execution contracts must not import bijux-dna-stage-contract:\n{}",
        offenders.join("\n")
    );
}

#[test]
fn policy__boundaries__purity_scans__engine_has_no_stage_contract_imports() {
    let root = repo_root();
    let mut offenders = Vec::new();
    let needles = [
        "bijux_dna_stage_contract",
        "bijux_dna_stages_fastq",
        "bijux_dna_stages_bam",
        "bijux_dna_runner",
    ];
    for file in collect_rs_files(&root.join("crates/bijux-dna-engine/src")) {
        let content = std::fs::read_to_string(&file).expect("read source");
        if needles.iter().any(|needle| content.contains(needle)) {
            offenders.push(file.display().to_string());
        }
    }
    bijux_dna_policies::policy_assert!(
        offenders.is_empty(),
        "bijux-dna-engine must not import stage-contract or stage crates:\n{}",
        offenders.join("\n")
    );
}

#[test]
fn policy__boundaries__purity_scans__execution_graph_has_no_stage_contract_symbols() {
    let root = repo_root();
    let path = root.join("crates/bijux-dna-core/src/contract/execution/graph.rs");
    let content = std::fs::read_to_string(&path).expect("read execution_graph.rs");
    let needles = ["StagePlanV1", "StagePlugin"];
    bijux_dna_policies::policy_assert!(
        !needles.iter().any(|needle| content.contains(needle)),
        "execution_graph.rs must not reference stage-contract symbols"
    );
}

#[test]
fn policy__boundaries__purity_scans__stage_specs_have_no_command_building() {
    let root = repo_root();
    let mut offenders = Vec::new();
    let needles = ["CommandSpecV1", "ContainerImageRefV1", "argv"];
    for entry in WalkDir::new(root.join("crates"))
        .max_open(10)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_file())
    {
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("rs") {
            continue;
        }
        if !path.to_string_lossy().contains("stage_specs") {
            continue;
        }
        if path.to_string_lossy().contains("/crates/bijux-dna-policies/tests/") {
            continue;
        }
        let content = std::fs::read_to_string(path).expect("read stage_specs source");
        if needles.iter().any(|needle| content.contains(needle)) {
            offenders.push(path.display().to_string());
        }
    }
    bijux_dna_policies::policy_assert!(
        offenders.is_empty(),
        "stage_specs must not build commands/images:\n{}",
        offenders.join("\n")
    );
}

#[test]
fn policy__boundaries__purity_scans__stage_crates_define_invocations_only_no_execution_effects() {
    let root = repo_root();
    let mut offenders = Vec::new();
    let deny_tokens = [
        "std::process::Command",
        "Command::new(",
        "execute_step(",
        "run_docker_command(",
        "run_apptainer_command(",
        "bijux_dna_runner",
    ];
    for crate_dir in ["crates/bijux-dna-stages-fastq/src", "crates/bijux-dna-stages-bam/src"] {
        for file in collect_rs_files(&root.join(crate_dir)) {
            let content = std::fs::read_to_string(&file).expect("read source");
            if deny_tokens.iter().any(|token| content.contains(token)) {
                offenders.push(file.display().to_string());
            }
        }
    }
    bijux_dna_policies::policy_assert!(
        offenders.is_empty(),
        "stage crates must define invocations only (no execution effects):\n{}",
        offenders.join("\n")
    );
}

#[test]
fn policy__boundaries__purity_scans__planners_only_build_execution_steps() {
    let root = repo_root();
    let allowlist = [
        "crates/bijux-dna-core",
        "crates/bijux-dna-planner-fastq",
        "crates/bijux-dna-planner-bam",
        "crates/bijux-dna-stage-contract",
    ];
    let execution_step_allowlist = [
        "crates/bijux-dna-api/src/runtime/run/reporting/local_workflows.rs",
        "crates/bijux-dna-api/src/runtime/run/reporting/failure_injection.rs",
    ];
    let mut offenders = Vec::new();
    for entry in WalkDir::new(root.join("crates"))
        .max_open(10)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_file())
    {
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("rs") {
            continue;
        }
        let rel = path.strip_prefix(&root).unwrap_or(path);
        let rel_str = rel.to_string_lossy();
        if !rel_str.contains("/src/") {
            continue;
        }
        if rel_str.ends_with("_tests.rs") {
            continue;
        }
        if allowlist.iter().any(|crate_name| rel_str.contains(crate_name)) {
            continue;
        }
        if execution_step_allowlist.iter().any(|allowed| rel_str == *allowed) {
            continue;
        }
        let content = std::fs::read_to_string(path).expect("read source");
        if production_builds_execution_step(&content) {
            offenders.push(rel_str.to_string());
        }
    }
    bijux_dna_policies::policy_assert!(
        offenders.is_empty(),
        "ExecutionStep construction must live in planners/stage-contract:\n{}",
        offenders.join("\n")
    );
}

#[test]
fn policy__boundaries__purity_scans__pipelines_do_not_embed_tool_names() {
    let root = repo_root();
    let mut offenders = Vec::new();
    let tool_ids = [
        "adapterremoval",
        "angsd",
        "authenticct",
        "bbduk",
        "bbmerge",
        "bayeshammer",
        "bwa",
        "cutadapt",
        "centrifuge",
        "fastp",
        "fastqc",
        "fastq_screen",
        "fastqvalidator",
        "fastqvalidator",
        "flash2",
        "fqtools",
        "gatk",
        "kaiju",
        "king",
        "kraken2",
        "lighter",
        "metaphlan",
        "mosdepth",
        "musket",
        "multiqc",
        "pear",
        "preseq",
        "prinseq",
        "pydamage",
        "rcorrector",
        "rxy",
        "samtools",
        "seqkit",
        "seqkit_stats",
        "seqpurge",
        "seqtk",
        "spades",
        "trim_galore",
        "trimmomatic",
        "umi_tools",
        "vsearch",
        "yleaf",
    ];
    let allowlisted_files = [
        "crates/bijux-dna-pipelines/src/bam/profile_invariants.rs",
        "crates/bijux-dna-pipelines/src/fastq/invariants.rs",
        "crates/bijux-dna-pipelines/src/lib.rs",
        "crates/bijux-dna-pipelines/src/vcf/mod.rs",
        "crates/bijux-dna-pipelines/src/bam/workflow_registry.rs",
    ];
    for file in collect_rs_files(&root.join("crates/bijux-dna-pipelines/src")) {
        let rel =
            file.strip_prefix(&root).unwrap_or(file.as_path()).to_string_lossy().replace('\\', "/");
        if allowlisted_files.iter().any(|allowed| rel.ends_with(allowed)) {
            continue;
        }
        let content = std::fs::read_to_string(&file).expect("read source");
        if tool_ids.iter().any(|tool| contains_tool_id_token(&content, tool)) {
            offenders.push(file.display().to_string());
        }
    }
    bijux_dna_policies::policy_assert!(
        offenders.is_empty(),
        "bijux-dna-pipelines must not embed tool ids in source:\n{}",
        offenders.join("\n")
    );
}

fn tool_roster_source_is_owned(relative_path: &str) -> bool {
    let allowed_paths = [
        "crates/bijux-dna-domain-compiler/src/lib.rs",
        "crates/bijux-dna-domain-compiler/src/compiler/support/status.rs",
        "crates/bijux-dna-containers-qa/src/image_qa/mod.rs",
        "crates/bijux-dna-containers/src/build.rs",
        "crates/bijux-dna-containers/src/build/defaults.rs",
        "crates/bijux-dna-core/src/id_catalog.rs",
        "crates/bijux-dna-planner-fastq/src/selection/tool_registry.rs",
        "crates/bijux-dna-planner-fastq/src/selection/tool_selection.rs",
        "crates/bijux-dna-planner-bam/src/selection/tool_registry.rs",
        "crates/bijux-dna-planner-bam/src/tool_adapters/tools/mod.rs",
        "crates/bijux-dna-domain-compiler/src/compiler_sections/domain_models_and_utils.rs",
        "crates/bijux-dna-domain-fastq/src/stages/contract.rs",
        "crates/bijux-dna-domain-bam/src/stage_specs/mod.rs",
        "crates/bijux-dna-api/src/internal/fastq/stages/preprocess/stage_backend_policy.rs",
        "crates/bijux-dna-containers-qa/src/image_qa/contracts.rs",
        "crates/bijux-dna-core/src/id_catalog/tool/fastq.rs",
        "crates/bijux-dna-core/src/id_catalog/tool/bam.rs",
        "crates/bijux-dna-domain-bam/src/artifacts.rs",
        "crates/bijux-dna-api/src/internal/handlers/cross/bam_exec_stage_postprocess.rs",
        "crates/bijux-dna-domain-fastq/src/contracts/parser_fixture_inventory.rs",
        "crates/bijux-dna-domain-bam/src/metrics/raw_parser_contract.rs",
        "crates/bijux-dna-domain-bam/src/benchmark_corpus_assignment.rs",
        "crates/bijux-dna-stage-contract/src/tool_binding/catalog.rs",
        // Fixture option projection belongs to planner policy; adapters own subsequent admission.
        "crates/bijux-dna-planner-fastq/src/planner/benchmark/fixture_parameters.rs",
        "crates/bijux-dna/src/commands/benchmark/readiness/stage_tool_containers.rs",
        "crates/bijux-dna/src/commands/benchmark/readiness/tool_centric_report.rs",
        "crates/bijux-dna/src/commands/benchmark/readiness/tool_serving_map.rs",
        "crates/bijux-dna/src/commands/benchmark/readiness/stage_tool_resources.rs",
        "crates/bijux-dna/src/commands/benchmark/readiness/pair_readiness.rs",
        "crates/bijux-dna/src/commands/benchmark/readiness/fastq_command_adapter_coverage.rs",
        "crates/bijux-dna-bench-model/src/contract/stage_tool_assets.rs",
        "crates/bijux-dna/src/commands/benchmark/readiness/adapter_missing_input_audit.rs",
        "crates/bijux-dna/src/commands/benchmark/readiness/corpus_asset_coverage_gate.rs",
        "crates/bijux-dna/src/commands/benchmark/local_adna_micro_pipeline.rs",
        "crates/bijux-dna-api/src/internal/fastq/stages/preprocess/stage_artifacts.rs",
    ];

    relative_path.starts_with("crates/bijux-dna-stage-contract/src/tool_binding/catalog/")
        || allowed_paths.contains(&relative_path)
}

#[test]
fn policy__boundaries__purity_scans__tool_rosters_are_confined_to_registry_sources() {
    let root = repo_root();
    let mut offenders = Vec::new();
    let roster_tokens = [
        "\"fastp\"",
        "\"cutadapt\"",
        "\"samtools\"",
        "\"kraken2\"",
        "\"pydamage\"",
        "\"verifybamid2\"",
        "\"schmutzi\"",
    ];

    for entry in WalkDir::new(root.join("crates"))
        .max_open(10)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_file())
    {
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("rs") {
            continue;
        }
        let rel = path.strip_prefix(&root).unwrap_or(path).to_string_lossy();
        if !rel.contains("/src/") {
            continue;
        }
        if tool_roster_source_is_owned(rel.as_ref()) {
            continue;
        }
        let content = std::fs::read_to_string(path).expect("read source");
        let roster_hits = production_tool_roster_hit_count(&content, &roster_tokens);
        if roster_hits >= 3 {
            offenders.push(rel.to_string());
        }
    }

    bijux_dna_policies::policy_assert!(
        offenders.is_empty(),
        "tool rosters must remain in registry sources or explicitly owned tool projections:\n{}",
        offenders.join("\n")
    );
}

#[test]
fn policy__boundaries__purity_scans__asset_roster_ownership_does_not_spread_to_neighbors() {
    let roster_tokens = ["\"kraken2\"", "\"schmutzi\"", "\"verifybamid2\""];
    let roster = r#"const TOOLS: &[&str] = &["kraken2", "schmutzi", "verifybamid2"];"#;
    assert_eq!(production_tool_roster_hit_count(roster, &roster_tokens), 3);
    assert!(tool_roster_source_is_owned(
        "crates/bijux-dna-bench-model/src/contract/stage_tool_assets.rs"
    ));

    for path in [
        "crates/bijux-dna-bench-model/src/contract/stage_tool_assets_other.rs",
        "crates/bijux-dna-bench-model/src/contract/stage_tool_assets/coverage.rs",
        "crates/bijux-dna-bench-model/src/contract/stage_tool_assets.rs/coverage.rs",
        "crates/bijux-dna-bench-model/src/contract/scientific_acceptance.rs",
        "crates/bijux-dna-bench-model/src/model/stage_tool_assets.rs",
        "crates/bijux-dna/src/commands/benchmark/readiness/stage_tool_assets.rs",
    ] {
        assert!(
            !tool_roster_source_is_owned(path),
            "undeclared roster source must not inherit asset contract ownership: {path}"
        );
    }
}

#[test]
fn policy__boundaries__purity_scans__tool_roster_scan_ignores_test_modules_only() {
    let roster_tokens = ["\"fastp\"", "\"cutadapt\"", "\"samtools\""];
    let test_only = r#"
        fn production() {}

        #[cfg(test)]
        mod tests {
            const TOOLS: &[&str] = &["fastp", "cutadapt", "samtools"];
        }
    "#;
    let production = r#"
        const TOOLS: &[&str] = &["fastp", "cutadapt", "samtools"];

        #[cfg(test)]
        mod tests {}
    "#;

    assert_eq!(production_tool_roster_hit_count(test_only, &roster_tokens), 0);
    assert_eq!(production_tool_roster_hit_count(production, &roster_tokens), 3);
}

#[test]
fn policy__boundaries__purity_scans__execution_step_scan_detects_production_beside_inline_tests() {
    let source = r"
fn production() { let _ = ExecutionStep { command: make_command(), image: make_image() }; }

#[cfg(test)]
mod tests { fn innocent() {} }
";
    assert!(production_builds_execution_step(source));
}

#[test]
fn policy__boundaries__purity_scans__execution_step_scan_detects_production_beside_literal_marker()
{
    let source = r##"
const EXAMPLE_MARKER: &str = "#[cfg(test)]";
fn production() { let _ = ExecutionStep { command: make_command(), image: make_image() }; }
"##;
    assert!(production_builds_execution_step(source));
}

#[test]
fn policy__boundaries__purity_scans__execution_step_scan_ignores_inline_test_only_construction() {
    let source = r"
fn production() {}

#[cfg(test)]
mod tests {
    fn sample() { let _ = ExecutionStep { command: make_command(), image: make_image() }; }
}
";
    assert!(!production_builds_execution_step(source));
}

#[test]
fn policy__boundaries__purity_scans__execution_step_scan_ignores_whole_file_test_construction() {
    let source = "#![cfg(test)]\nfn sample() { let _ = ExecutionStep { command: make_command(), image: make_image() }; }\n";
    assert!(!production_builds_execution_step(source));
}

#[test]
fn policy__boundaries__purity_scans__execution_step_scan_detects_ordinary_production() {
    let source = "fn production() { let _ = ExecutionStep { command: make_command(), image: make_image() }; }";
    assert!(production_builds_execution_step(source));
}

#[test]
fn policy__boundaries__purity_scans__execution_step_scan_retains_constructor_field_admission() {
    for source in
        ["ExecutionStep { command: make_command() }", "ExecutionStep { image: make_image() }"]
    {
        assert!(production_builds_execution_step(source));
    }
    for source in
        ["ExecutionStep {}", "CommandSpec { command: make_command() }", "fn production() {}"]
    {
        assert!(!production_builds_execution_step(source));
    }
}
