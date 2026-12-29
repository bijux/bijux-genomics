#[test]
#[allow(clippy::too_many_lines)]
fn policy__boundaries__workspace__workspace_no_ad_hoc_fs_write() {
    let root = workspace_root();
    let mut offenders = Vec::new();
    let allowed_prefixes = [
        "crates/bijux-dna/src/commands/benchmark/",
        "crates/bijux-dna/src/commands/fixtures/",
        "crates/bijux-dna/src/commands/fastq/meta/",
        "crates/bijux-dna-api/src/internal/fastq/stages/",
        "crates/bijux-dna-api/src/internal/handlers/cross/",
        "crates/bijux-dna-api/src/support/reference_resolution/",
        "crates/bijux-dna-api/src/v1/bench/",
        "crates/bijux-dna-api/src/v1/run/",
        "crates/bijux-dna-bench/src/repo/",
        "crates/bijux-dna-bench/src/workflow/stage_report/",
        "crates/bijux-dna-containers/src/build/",
        "crates/bijux-dna-containers/src/evidence/",
        "crates/bijux-dna-core/src/foundation/",
        "crates/bijux-dna-db-ena/src/",
        "crates/bijux-dna-db-ref/src/",
        "crates/bijux-dna-dev/src/commands/",
        "crates/bijux-dna-domain-bam/src/metrics/",
        "crates/bijux-dna-domain-compiler/src/compiler/validation/",
        "crates/bijux-dna-domain-fastq/src/observer/parse/",
        "crates/bijux-dna-domain-fastq/src/stages/contract/runtime/",
        "crates/bijux-dna-runner/src/backend/slurm/qualification/",
        "crates/bijux-dna-stages-vcf/src/",
    ];
    // Campaign lifecycle effects are scoped to admitted publication/cache roots;
    // adjacent contracts exercise those effects against isolated fixtures.
    let effect_owner_paths = [
        "crates/bijux-dna-bench-bam-proofs/src/parser_probes/alignment.rs",
        "crates/bijux-dna-bench-bam-proofs/src/parser_probes/authenticity.rs",
        "crates/bijux-dna-bench-bam-proofs/src/parser_probes/contamination.rs",
        "crates/bijux-dna-bench-bam-proofs/src/parser_probes/damage.rs",
        "crates/bijux-dna-bench-bam-proofs/src/parser_probes/genotyping.rs",
        "crates/bijux-dna-bench-bam-proofs/src/parser_probes/kinship.rs",
        "crates/bijux-dna-bench-bam-proofs/src/parser_probes/sex.rs",
        "crates/bijux-dna-dev/src/runtime/owned_artifacts.rs",
        "crates/bijux-dna-bench-campaign/src/cache/cloning.rs",
        "crates/bijux-dna-bench-campaign/src/cache/lifecycle.rs",
        "crates/bijux-dna-bench-campaign/src/cache/contracts.rs",
        "crates/bijux-dna-bench-campaign/src/cache/warmup.rs",
        "crates/bijux-dna-bench-campaign/src/campaign/service.rs",
        "crates/bijux-dna-bench-campaign/src/campaign/publication.rs",
        "crates/bijux-dna-bench-campaign/src/campaign/contracts.rs",
        "crates/bijux-dna-bench-campaign/src/qc/prepare.rs",
        "crates/bijux-dna-bench-campaign/src/qc/upstream.rs",
        "crates/bijux-dna-bench-campaign/src/qc/contracts.rs",
    ];
    let legacy_allowlist: BTreeSet<&str> = BTreeSet::from([
        "crates/bijux-dna/src/commands/bench_suite/bench_suite_part1.rs",
        "crates/bijux-dna/src/commands/benchmark_config.rs",
        "crates/bijux-dna/src/commands/benchmark_corpus_fastq.rs",
        "crates/bijux-dna/src/commands/benchmark_repo_checks.rs",
        "crates/bijux-dna/src/commands/benchmark_taxonomy_database.rs",
        "crates/bijux-dna/src/commands/benchmark_workspace.rs",
        "crates/bijux-dna/src/commands/benchmark_publication/corpus_dossier.rs",
        "crates/bijux-dna/src/commands/benchmark_publication/docs_status.rs",
        "crates/bijux-dna/src/commands/benchmark_publication/dossier_index.rs",
        "crates/bijux-dna/src/commands/benchmark_publication/mod.rs",
        "crates/bijux-dna/src/commands/benchmark_publication/remediation.rs",
        "crates/bijux-dna/src/commands/benchmark_publication/results_status.rs",
        "crates/bijux-dna/src/commands/cli/env/env_registry_commands.rs",
        "crates/bijux-dna/src/commands/cli/env/env_runtime_support.rs",
        "crates/bijux-dna/src/commands/corpus.rs",
        "crates/bijux-dna/src/commands/ena/ena_impl.rs",
        "crates/bijux-dna/src/commands/example.rs",
        "crates/bijux-dna/src/commands/hpc/hpc_impl.rs",
        "crates/bijux-dna/src/commands/vcf/vcf_impl.rs",
        "crates/bijux-dna-api/src/internal/fastq/stages/merge_pairs.rs",
        "crates/bijux-dna-api/src/internal/fastq/stages/trim_reads.rs",
        "crates/bijux-dna-api/src/internal/fastq/stages/trim_terminal_damage.rs",
        "crates/bijux-dna-api/src/support/reference_resolution.rs",
        "crates/bijux-dna-db-ena/src/cli/manifest.rs",
        "crates/bijux-dna-db-ena/src/download/execute.rs",
        "crates/bijux-dna-db-ena/src/download.rs",
        "crates/bijux-dna-db-ena/src/main.rs",
        "crates/bijux-dna-core/src/foundation/input_assessment.rs",
        "crates/bijux-dna-dev/src/commands/ops/mod.rs",
        "crates/bijux-dna-stages-vcf/src/pipeline.rs",
        "crates/bijux-dna-stages-vcf/src/pipeline/calling/mod.rs",
        "crates/bijux-dna-stages-vcf/src/pipeline/imputation/postprocess.rs",
        "crates/bijux-dna-stages-vcf/src/pipeline/imputation/workflow.rs",
        "crates/bijux-dna-stages-vcf/src/pipeline/orchestration/mod.rs",
        "crates/bijux-dna-stages-vcf/src/pipeline/population_panel/panel_output.rs",
        "crates/bijux-dna-stages-vcf/src/pipeline_sections/imputation/imputation_core.rs",
        "crates/bijux-dna-stages-vcf/src/pipeline_sections/imputation/impute_and_postprocess_workflow.rs",
        "crates/bijux-dna-stages-vcf/src/pipeline_sections/execution/population_and_panel_prep_helpers.rs",
        "crates/bijux-dna-stages-vcf/src/pipeline_sections/execution/call_filter_and_gl.rs",
        "crates/bijux-dna-stages-vcf/src/pipeline_sections/execution/runtime_and_orchestration.rs",
        "crates/bijux-dna-stages-vcf/src/pipeline_sections/postprocess/filter_and_stats_stages.rs",
        "crates/bijux-dna-stages-vcf/src/pipeline_sections/postprocess/postprocess_output_normalization.rs",
        "crates/bijux-dna-stages-vcf/src/vcf_io.rs",
        "crates/bijux-dna-api/src/internal/fastq/stages/preprocess/stage_backend_policy.rs",
        "crates/bijux-dna-api/src/internal/handlers/cross/bam_exec_contracts.rs",
        "crates/bijux-dna-db-ena/src/manifest_store.rs",
        "crates/bijux-dna-db-ena/src/download/transfer.rs",
        "crates/bijux-dna/src/commands/benchmark/publication/results_status.rs",
        "crates/bijux-dna/src/commands/benchmark/publication/corpus_dossier.rs",
        "crates/bijux-dna/src/commands/benchmark/publication/docs_status.rs",
        "crates/bijux-dna/src/commands/benchmark/publication/mod.rs",
        "crates/bijux-dna/src/commands/benchmark/publication/remediation.rs",
        "crates/bijux-dna/src/commands/benchmark/publication/dossier_index.rs",
        "crates/bijux-dna/src/commands/benchmark/taxonomy_database.rs",
        "crates/bijux-dna/src/commands/benchmark/config.rs",
        "crates/bijux-dna/src/commands/benchmark/workspace/layout_status.rs",
        "crates/bijux-dna/src/commands/benchmark/corpus_fastq/report_qc_support.rs",
        "crates/bijux-dna/src/commands/benchmark/corpus_fastq/mod.rs",
        "crates/bijux-dna/src/commands/benchmark/corpus_fastq/sortmerna_support.rs",
        "crates/bijux-dna/src/commands/benchmark/workspace.rs",
        "crates/bijux-dna/src/commands/benchmark/repo_checks.rs",
        "crates/bijux-dna/src/commands/corpus/mod.rs",
        "crates/bijux-dna-api/src/support/reference_resolution/local.rs",
        "crates/bijux-dna-domain-fastq/src/stages/contract/runtime/build_rrna_db.rs",
        "crates/bijux-dna-domain-fastq/src/stages/contract/runtime/concatenate_lanes.rs",
        "crates/bijux-dna-domain-fastq/src/stages/contract/runtime/detect_adapters.rs",
        "crates/bijux-dna-domain-fastq/src/stages/contract/runtime/layout_classification.rs",
        "crates/bijux-dna-domain-fastq/src/stages/contract/runtime/demultiplex_reads.rs",
        "crates/bijux-dna-domain-fastq/src/stages/contract/runtime/fastq_io.rs",
        "crates/bijux-dna-domain-fastq/src/stages/contract/runtime/trim_reads.rs",
        "crates/bijux-dna-domain-fastq/src/stages/contract/runtime/deplete_reference_contaminants.rs",
        "crates/bijux-dna-domain-fastq/src/stages/contract/runtime/estimate_library_complexity_prealign.rs",
        "crates/bijux-dna-domain-fastq/src/stages/contract/runtime/build_taxonomy_db.rs",
        "crates/bijux-dna-domain-fastq/src/stages/contract/runtime/detect_duplicates_premerge.rs",
        "crates/bijux-dna-domain-fastq/src/stages/contract/runtime/detect_instrument_artifacts.rs",
        "crates/bijux-dna-domain-fastq/src/stages/contract/runtime/edna_branch.rs",
        "crates/bijux-dna-domain-fastq/src/stages/contract/runtime/deplete_host.rs",
        "crates/bijux-dna-domain-fastq/src/stages/contract/runtime/prepare_host_reference_bundle.rs",
        "crates/bijux-dna-domain-fastq/src/stages/contract/runtime/validate_reads.rs",
        "crates/bijux-dna-domain-fastq/src/stages/contract/runtime/qc_manifest.rs",
        "crates/bijux-dna-domain-fastq/src/stages/contract/runtime/build_contaminant_db.rs",
        "crates/bijux-dna-domain-fastq/src/stages/contract/runtime/chunked_preprocess.rs",
        "crates/bijux-dna-domain-fastq/src/stages/contract/runtime/asset_verification.rs",
        "crates/bijux-dna-domain-fastq/src/stages/contract/runtime/deplete_rrna.rs",
        "crates/bijux-dna-domain-fastq/src/stages/contract/runtime/screen_taxonomy.rs",
        "crates/bijux-dna-domain-fastq/src/stages/contract/runtime/normalize_read_names.rs",
        "crates/bijux-dna-domain-fastq/src/stages/contract/runtime/subsample_reads.rs",
        "crates/bijux-dna-domain-fastq/src/stages/contract/runtime/provenance_snapshot.rs",
        "crates/bijux-dna-domain-fastq/src/stages/contract/runtime/repair_pairs.rs",
        "crates/bijux-dna-domain-fastq/src/stages/contract/runtime/interleave_reads.rs",
        "crates/bijux-dna-domain-fastq/src/stages/contract/runtime/extract_umis.rs",
        "crates/bijux-dna-domain-fastq/src/stages/contract/runtime/deinterleave_reads.rs",
        "crates/bijux-dna-domain-compiler/src/compiler/validation/strict_stage_schemas.rs",
        "crates/bijux-dna-db-ref/src/resolution/reference_assets.rs",
        "crates/bijux-dna-domain-bam/src/artifacts.rs",
        "crates/bijux-dna-domain-bam/src/artifacts/transformation/sort_index.rs",
        "crates/bijux-dna-api/src/v1/run/runtime_support.rs",
        "crates/bijux-dna-dev/src/commands/ops/tooling/operator_workflow_maturity.rs",
        "crates/bijux-dna-dev/src/commands/ops/tooling/scientific_caveat_propagation.rs",
        "crates/bijux-dna-domain-vcf/src/artifacts.rs",
        "crates/bijux-dna-bench/src/workflow/bam_mapping_summary/parameters.rs",
        "crates/bijux-dna-bench/src/workflow/reference_materialization.rs",
        "crates/bijux-dna-bench/src/workflow/run_index.rs",
        "crates/bijux-dna-containers/src/site_policy/repository_archive.rs",
        "crates/bijux-dna-containers/src/site_policy/repository_freeze.rs",
        "crates/bijux-dna-runner/src/step_runner/external_artifact.rs",
    ]);
    let needles = [
        "std::fs::write(",
        "fs::write(",
        "std::fs::rename(",
        "fs::rename(",
        "std::fs::remove_file(",
        "fs::remove_file(",
        "std::fs::create_dir_all(",
        "fs::create_dir_all(",
    ];
    for path in crate_dirs() {
        let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
        if name == "bijux-dna-infra" {
            continue;
        }
        for entry in walkdir::WalkDir::new(path.join("src")).max_open(10)
            .into_iter()
            .filter_map(Result::ok)
            .filter(|entry| entry.path().extension().and_then(|s| s.to_str()) == Some("rs"))
        {
            let rel = entry.path().strip_prefix(&root).unwrap_or(entry.path());
            let rel_string = rel.display().to_string();
            if effect_owner_paths.contains(&rel_string.as_str())
                || legacy_allowlist.contains(rel_string.as_str())
                || allowed_prefixes.iter().any(|prefix| rel_string.starts_with(prefix))
            {
                continue;
            }
            let content = bijux_dna_testkit::workspace_support::strip_rust_test_modules(
                &std::fs::read_to_string(entry.path()).unwrap_or_default(),
            );
            if needles.iter().any(|needle| content.contains(needle)) {
                offenders.push(rel_string);
            }
        }
    }
    bijux_dna_policies::policy_assert!(
        offenders.is_empty(),
        "ad-hoc fs writes/renames/removals/dir-creation are forbidden outside bijux-dna-infra: {offenders:?}"
    );
}

#[test]
fn policy__boundaries__workspace__engine_has_no_domain_keywords() {
    let root = workspace_root();
    let engine_root = root.join("crates").join("bijux-dna-engine").join("src");
    let denylist =
        ["fastq", "bam", "qc_post", "retention", "adapter_bank", "adapters", "fastqc", "multiqc"];
    let mut offenders = Vec::new();
    for entry in walkdir::WalkDir::new(&engine_root).max_open(10)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|entry| entry.path().extension().and_then(|s| s.to_str()) == Some("rs"))
    {
        let content = std::fs::read_to_string(entry.path()).unwrap_or_default();
        let lower = content.to_lowercase();
        if denylist.iter().any(|token| lower.contains(token)) {
            let rel = entry.path().strip_prefix(&root).unwrap_or(entry.path());
            offenders.push(rel.display().to_string());
        }
    }
    bijux_dna_policies::policy_assert!(
        offenders.is_empty(),
        "engine must not contain domain keywords: {offenders:?}"
    );
}

#[test]
fn policy__boundaries__workspace__api_has_no_planning_policy() {
    let root = workspace_root();
    let api_root = root.join("crates").join("bijux-dna-api").join("src");
    let mut offenders = Vec::new();
    for entry in walkdir::WalkDir::new(&api_root).max_open(10)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|entry| entry.path().extension().and_then(|s| s.to_str()) == Some("rs"))
    {
        let content = std::fs::read_to_string(entry.path()).unwrap_or_default();
        if defines_api_planning_policy(&content) {
            let rel = entry.path().strip_prefix(&root).unwrap_or(entry.path());
            offenders.push(rel.display().to_string());
        }
    }
    bijux_dna_policies::policy_assert!(
        offenders.is_empty(),
        "api must not implement planning policy: {offenders:?}"
    );
}

fn defines_api_planning_policy(source: &str) -> bool {
    const DECLARATION_KINDS: &[&str] =
        &["const", "enum", "fn", "mod", "static", "struct", "trait", "type"];
    const PLANNING_IDENTIFIERS: &[&str] = &[
        "normalize_stage",
        "normalize_tool",
        "smart_pipeline",
        "smartpipeline",
        "stage_order",
        "stageorder",
        "tool_list",
    ];

    let normalized = source.to_ascii_lowercase();
    let tokens = normalized
        .split(|character: char| !(character.is_ascii_alphanumeric() || character == '_'))
        .filter(|token| !token.is_empty())
        .collect::<Vec<_>>();
    tokens.windows(2).any(|pair| {
        DECLARATION_KINDS.contains(&pair[0])
            && PLANNING_IDENTIFIERS.iter().any(|identifier| {
                pair[1]
                    .strip_prefix(identifier)
                    .is_some_and(|suffix| suffix.is_empty() || suffix.starts_with('_'))
            })
    })
}

#[test]
fn policy__boundaries__workspace__api_planning_scan_distinguishes_reexports_from_definitions() {
    assert!(!defines_api_planning_policy(
        "pub use bijux_dna_bench::{choose_canonical_tool_id, normalize_tool_id};"
    ));
    assert!(defines_api_planning_policy(
        "pub fn normalize_tool_id(tool_id: &str) -> String { tool_id.to_string() }"
    ));
    assert!(defines_api_planning_policy("pub struct SmartPipeline;"));
}

#[test]
fn policy__boundaries__workspace__workspace_bans_thin_mod_rs() {
    let mut offenders = Vec::new();
    let allowlist = [
        "/crates/bijux-dna-core/src/public_api/metrics/mod.rs",
        "/crates/bijux-dna-core/src/public_api/identity/mod.rs",
        "/crates/bijux-dna-core/src/public_api/contracts/mod.rs",
        "/crates/bijux-dna-core/src/public_api/catalog/mod.rs",
        "/crates/bijux-dna-core/src/public_api/ergonomics/mod.rs",
    ];
    for path in crate_dirs() {
        for mod_path in walkdir::WalkDir::new(path.join("src")).max_open(10)
            .into_iter()
            .filter_map(Result::ok)
            .filter(|entry| entry.file_name() == "mod.rs")
        {
            let path_s = mod_path.path().to_string_lossy();
            if allowlist.iter().any(|allowed| path_s.ends_with(allowed)) {
                continue;
            }
            let content = std::fs::read_to_string(mod_path.path()).unwrap_or_default();
            let mut lines = Vec::new();
            for line in content.lines() {
                let line = line.trim();
                if line.is_empty()
                    || line.starts_with("//")
                    || line.starts_with("#[")
                    || line.starts_with("/*")
                {
                    continue;
                }
                lines.push(line.to_string());
            }
            if lines.len() == 1 && lines[0].starts_with("pub use ") {
                offenders.push(mod_path.path().display().to_string());
            }
        }
    }
    bijux_dna_policies::policy_assert!(
        offenders.is_empty(),
        "thin mod.rs files are not allowed: {offenders:?}"
    );
}

#[test]
fn policy__boundaries__workspace__workspace_domain_symmetry_contract() {
    let crates = collect_workspace_crates();
    let domains = ["bijux-dna-domain-fastq", "bijux-dna-domain-bam"];
    let required = ["metrics", "params", "types", "invariants", "pipeline_contract"];
    let mut domain_sets = Vec::new();
    for name in domains {
        let crate_dir = crates
            .get(name)
            .unwrap_or_else(|| bijux_dna_policies::policy_panic!("missing crate dir for {name}"));
        let src = crate_dir.join("src");
        let mut present = BTreeSet::new();
        for item in required {
            let exists = src.join(item).exists() || src.join(format!("{item}.rs")).exists();
            if exists {
                present.insert(item.to_string());
            }
        }
        bijux_dna_policies::policy_assert_eq!(
            present.len(),
            required.len(),
            "domain {name} missing required modules: {:?}",
            required.iter().filter(|item| !present.contains(**item)).collect::<Vec<_>>()
        );
        domain_sets.push((name, present));
    }
    let base = &domain_sets[0].1;
    for (name, set) in &domain_sets[1..] {
        bijux_dna_policies::policy_assert_eq!(
            base,
            set,
            "domain module symmetry mismatch between {} and {}: {:?} vs {:?}",
            domain_sets[0].0,
            name,
            base,
            set
        );
    }
}

#[test]
fn policy__boundaries__workspace__engine_src_has_no_domain_id_catalog() {
    let root = workspace_root();
    let engine_src = root.join("crates").join("bijux-dna-engine").join("src");
    let mut offenders = Vec::new();
    let needles = ["fastq.", "bam.", "vcf."];
    for entry in walkdir::WalkDir::new(&engine_src).max_open(10)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|entry| entry.path().extension().and_then(|s| s.to_str()) == Some("rs"))
    {
        let content = std::fs::read_to_string(entry.path()).unwrap_or_default();
        if needles.iter().any(|needle| content.contains(needle)) {
            offenders.push(
                entry.path().strip_prefix(&root).unwrap_or(entry.path()).display().to_string(),
            );
        }
    }
    bijux_dna_policies::policy_assert!(
        offenders.is_empty(),
        "bijux-dna-engine/src must not contain domain stage IDs: {offenders:?}"
    );
}

#[test]
fn policy__boundaries__workspace__engine_has_no_tool_normalization_policy() {
    let root = workspace_root();
    let engine_src = root.join("crates").join("bijux-dna-engine").join("src");
    let mut offenders = Vec::new();
    let banned_tokens = ["normalize_tool", "normalize_stage", "tool_list"];
    for entry in walkdir::WalkDir::new(&engine_src).max_open(10)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|entry| entry.path().extension().and_then(|s| s.to_str()) == Some("rs"))
    {
        let content = std::fs::read_to_string(entry.path()).unwrap_or_default();
        if banned_tokens.iter().any(|token| content.contains(token)) {
            offenders.push(
                entry.path().strip_prefix(&root).unwrap_or(entry.path()).display().to_string(),
            );
        }
    }
    bijux_dna_policies::policy_assert!(
        offenders.is_empty(),
        "bijux-dna-engine must not define tool normalization: {offenders:?}"
    );
}

#[test]
fn slow__policy__boundaries__workspace__workspace_bans_resource_fork_artifacts(
) -> anyhow::Result<()> {
    let root = workspace_root();
    let offenders = inspect_resource_forks(&root)?.offenders;
    bijux_dna_policies::policy_assert!(
        offenders.is_empty(),
        "resource fork artifacts (._*) are not allowed: {offenders:?}"
    );
    Ok(())
}
#[derive(Debug)]
struct ResourceForkInspection {
    offenders: Vec<String>,
    entries_visited: usize,
    entered_root_outputs: usize,
}

fn is_root_resource_output_path(root: &std::path::Path, path: &std::path::Path) -> bool {
    path.strip_prefix(root).ok().and_then(|relative| relative.components().next()).is_some_and(
        |component| component.as_os_str().to_str().is_some_and(|name| EXCLUDE_DIRS.contains(&name)),
    )
}

fn inspect_resource_forks(root: &std::path::Path) -> anyhow::Result<ResourceForkInspection> {
    anyhow::ensure!(
        root.is_dir(),
        "governed repository root is missing or not a directory: {}",
        root.display()
    );
    let root = root.to_path_buf();
    let mut entries_visited = 0usize;
    let mut entered_root_outputs = 0usize;
    let mut offenders = Vec::new();
    for entry in walkdir::WalkDir::new(&root).max_open(10).into_iter().filter_entry(|entry| {
        !entry.file_type().is_dir() || !is_root_resource_output_path(&root, entry.path())
    }) {
        let entry = entry?;
        if !entry.file_type().is_file() {
            continue;
        }
        entries_visited += 1;
        if is_root_resource_output_path(&root, entry.path()) {
            entered_root_outputs += 1;
        }
        let name = entry.file_name().to_string_lossy();
        if name.starts_with("._") {
            offenders.push(
                entry.path().strip_prefix(&root).unwrap_or(entry.path()).display().to_string(),
            );
        }
    }
    Ok(ResourceForkInspection { offenders, entries_visited, entered_root_outputs })
}

include!("metadata/resource_forks_tests.rs");

#[test]
fn policy__boundaries__workspace__workspace_has_no_legacy_bijux_packages() {
    let root = workspace_root();
    let mut offenders = Vec::new();
    for entry in walkdir::WalkDir::new(root.join("crates")).max_open(10)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_name() == "Cargo.toml")
    {
        let content = std::fs::read_to_string(entry.path()).unwrap_or_default();
        for line in content.lines() {
            let line = line.trim();
            if !line.starts_with("name") {
                continue;
            }
            if let Some((_, value)) = line.split_once('=') {
                let name = value.trim().trim_matches('"');
                if name.starts_with("bijux-") && !name.starts_with("bijux-dna") {
                    offenders.push(
                        entry
                            .path()
                            .strip_prefix(&root)
                            .unwrap_or(entry.path())
                            .display()
                            .to_string(),
                    );
                }
            }
        }
    }
    bijux_dna_policies::policy_assert!(
        offenders.is_empty(),
        "workspace Cargo.toml package names must use bijux-dna-* (no legacy bijux-*): {offenders:?}"
    );
}
const EXCLUDE_DIRS: &[&str] = &[".git", "target", "artifacts", "site", "node_modules"];
