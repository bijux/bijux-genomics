use std::collections::BTreeSet;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use anyhow::{bail, ensure, Context, Result};
use regex::Regex;
use sha2::{Digest, Sha256};
use walkdir::WalkDir;

use super::model::{RepositoryFreezeRequest, RepositoryFreezeScope};
use super::validation::{safe_checkout_path, validate_container_governance_host};

const CONTRACT_CHECKOUT_PATHS: [&str; 3] =
    ["benchmarks/contracts", "benchmarks/execution", "containers/contracts"];
const SNAPSHOT_INODE_MARGIN_MINIMUM: u64 = 1_024;

/// Materialize or verify an immutable, self-contained repository snapshot under the governed root.
///
/// # Errors
/// Returns an error when policy or host admission fails, the source repository is dirty, the
/// commit is unavailable, a requested path is unsafe, or Git cannot create and verify the
/// snapshot.
pub fn freeze_repository(request: &RepositoryFreezeRequest) -> Result<PathBuf> {
    validate_request(request)?;
    let active = &request.governance.paths.active_repository;
    ensure!(active.is_dir(), "active repository does not exist: {}", active.display());
    ensure!(
        git_text(active, &["status", "--porcelain"])?.is_empty(),
        "active repository must be clean before freezing"
    );
    git_text(active, &["cat-file", "-e", &format!("{}^{{commit}}", request.commit)])?;

    let checkout_paths = normalized_checkout_paths(request)?;
    let target = freeze_target(request, &checkout_paths);
    if target.symlink_metadata().is_ok() {
        verify_existing_freeze(&target, &request.commit)?;
        make_snapshot_read_only(&target)?;
        verify_read_only_snapshot(&target)?;
        return Ok(target);
    }
    ensure_freeze_storage_capacity(request, &checkout_paths)?;
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("create frozen repository parent {}", parent.display()))?;
    }
    create_snapshot(request, &target, &checkout_paths)?;
    if let Err(error) = verify_existing_freeze(&target, &request.commit) {
        let cleanup = remove_incomplete_snapshot(&target);
        return Err(error).context(format!(
            "verify frozen repository snapshot{}",
            if cleanup { "" } else { "; cleanup failed" }
        ));
    }
    Ok(target)
}

fn ensure_freeze_storage_capacity(
    request: &RepositoryFreezeRequest,
    checkout_paths: &[PathBuf],
) -> Result<()> {
    let path = existing_ancestor(&request.governance.paths.frozen_repositories)?;
    let available_bytes = df_available(path, "-Pk")?
        .checked_mul(1024)
        .context("available filesystem byte count overflowed")?;
    ensure!(
        available_bytes >= request.governance.preflight.minimum_available_bytes,
        "repository freeze requires at least {} available bytes but only {available_bytes} are available",
        request.governance.preflight.minimum_available_bytes
    );
    let available_inodes = df_available(path, "-Pi")?;
    let estimated_snapshot_inodes = estimated_snapshot_inodes(
        &request.governance.paths.active_repository,
        &request.commit,
        checkout_paths,
    )?;
    let required_inodes = required_freeze_inodes(
        request.governance.preflight.minimum_available_inodes,
        estimated_snapshot_inodes,
    );
    ensure!(
        available_inodes >= required_inodes,
        "repository freeze requires at least {} reserve plus {estimated_snapshot_inodes} estimated snapshot inodes ({required_inodes} available inodes total) but only {available_inodes} are available",
        request.governance.preflight.minimum_available_inodes,
    );
    Ok(())
}

fn estimated_snapshot_inodes(
    active_repository: &Path,
    commit: &str,
    checkout_paths: &[PathBuf],
) -> Result<u64> {
    let git_metadata_inodes = WalkDir::new(active_repository.join(".git"))
        .max_open(10)
        .follow_links(false)
        .into_iter()
        .try_fold(0_u64, |count, entry| {
            entry.context("estimate repository Git metadata inode footprint")?;
            count.checked_add(1).context("estimated Git metadata inode count overflowed")
        })?;
    let output = git(
        active_repository,
        &[
            "ls-tree".to_string(),
            "-r".to_string(),
            "-z".to_string(),
            "--name-only".to_string(),
            commit.to_string(),
        ],
    )?;
    let mut files = 0_u64;
    let mut directories = BTreeSet::new();
    for raw in output.stdout.split(|byte| *byte == 0).filter(|path| !path.is_empty()) {
        let relative = PathBuf::from(
            std::str::from_utf8(raw).context("tracked repository path is not UTF-8")?,
        );
        if !checkout_paths.is_empty()
            && !checkout_paths
                .iter()
                .any(|prefix| relative == *prefix || relative.starts_with(prefix))
        {
            continue;
        }
        files = files.checked_add(1).context("tracked snapshot file count overflowed")?;
        let mut parent = relative.parent();
        while let Some(path) = parent.filter(|path| !path.as_os_str().is_empty()) {
            directories.insert(path.to_path_buf());
            parent = path.parent();
        }
    }
    let checkout_inodes = files
        .checked_add(
            u64::try_from(directories.len()).context("tracked directory count exceeds u64")?,
        )
        .and_then(|count| count.checked_add(1))
        .context("tracked snapshot inode count overflowed")?;
    let base = git_metadata_inodes
        .checked_add(checkout_inodes)
        .context("estimated repository snapshot inode count overflowed")?;
    let margin = base.saturating_div(10).max(SNAPSHOT_INODE_MARGIN_MINIMUM);
    base.checked_add(margin).context("snapshot inode safety margin overflowed")
}

fn required_freeze_inodes(reserve: u64, estimated_snapshot_inodes: u64) -> u64 {
    reserve.saturating_add(estimated_snapshot_inodes)
}

fn existing_ancestor(path: &Path) -> Result<&Path> {
    let mut candidate = path;
    loop {
        if candidate.try_exists().with_context(|| {
            format!("inspect repository freeze storage path {}", candidate.display())
        })? {
            return Ok(candidate);
        }
        candidate = candidate.parent().with_context(|| {
            format!("repository freeze storage path has no existing ancestor: {}", path.display())
        })?;
    }
}

fn df_available(path: &Path, mode: &str) -> Result<u64> {
    let output = Command::new("df")
        .env("LC_ALL", "C")
        .arg(mode)
        .arg(path)
        .output()
        .with_context(|| format!("inspect repository freeze storage at {}", path.display()))?;
    if !output.status.success() {
        bail!("df {mode} failed: {}", String::from_utf8_lossy(&output.stderr).trim());
    }
    let stdout = String::from_utf8(output.stdout).context("df output is not UTF-8")?;
    stdout
        .lines()
        .last()
        .and_then(|line| line.split_whitespace().nth(3))
        .context("df output omits available storage")?
        .parse::<u64>()
        .context("df available storage is not an integer")
}

/// Verify that a repository snapshot is commit-exact, self-contained, clean, and read-only.
///
/// # Errors
/// Returns an error when the commit identity is malformed, the snapshot is unavailable or
/// mutable, Git metadata depends on external object storage, or repository state differs.
pub fn verify_frozen_repository(target: &Path, commit: &str) -> Result<()> {
    ensure!(
        Regex::new(r"^[0-9a-f]{40}$")?.is_match(commit),
        "frozen repository commit must be a full Git commit"
    );
    verify_existing_freeze(target, commit)?;
    verify_read_only_snapshot(target)
}

fn validate_request(request: &RepositoryFreezeRequest) -> Result<()> {
    validate_container_governance_host(&request.governance, &request.hostname)?;
    ensure!(
        Regex::new(r"^[0-9a-f]{40}$")?.is_match(&request.commit),
        "frozen repository commit must be a full Git commit"
    );
    match request.scope {
        RepositoryFreezeScope::Sources => {
            ensure!(
                Regex::new(r"^[a-z][a-z0-9-]*$")?.is_match(&request.source_namespace),
                "source freeze namespace must be a durable path identity"
            );
            ensure!(
                !request.checkout_paths.is_empty(),
                "source freeze requires at least one checkout path"
            );
            for path in &request.checkout_paths {
                safe_checkout_path(path)?;
            }
        }
        RepositoryFreezeScope::Contracts | RepositoryFreezeScope::Complete => {
            ensure!(
                request.checkout_paths.is_empty(),
                "checkout paths are valid only for a source freeze"
            );
            ensure!(
                request.source_namespace == "source-freezes",
                "source freeze namespace is valid only for a source freeze"
            );
        }
    }
    Ok(())
}

fn normalized_checkout_paths(request: &RepositoryFreezeRequest) -> Result<Vec<PathBuf>> {
    match request.scope {
        RepositoryFreezeScope::Contracts => {
            Ok(CONTRACT_CHECKOUT_PATHS.iter().map(PathBuf::from).collect())
        }
        RepositoryFreezeScope::Sources => request
            .checkout_paths
            .iter()
            .map(|path| safe_checkout_path(path))
            .collect::<Result<BTreeSet<_>>>()
            .map(|paths| paths.into_iter().collect()),
        RepositoryFreezeScope::Complete => Ok(Vec::new()),
    }
}

fn freeze_target(request: &RepositoryFreezeRequest, checkout_paths: &[PathBuf]) -> PathBuf {
    let root = &request.governance.paths.frozen_repositories;
    match request.scope {
        RepositoryFreezeScope::Contracts => root.join("contract-snapshots").join(&request.commit),
        RepositoryFreezeScope::Sources => {
            let mut digest = Sha256::new();
            for (index, path) in checkout_paths.iter().enumerate() {
                if index > 0 {
                    digest.update([0]);
                }
                digest.update(path.to_string_lossy().as_bytes());
            }
            let identity = hex_bytes(&digest.finalize());
            root.join(&request.source_namespace).join(format!(
                "{}-{}",
                request.commit,
                &identity[..12]
            ))
        }
        RepositoryFreezeScope::Complete => root.join(&request.commit),
    }
}

fn hex_bytes(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut encoded = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        encoded.push(char::from(HEX[usize::from(byte >> 4)]));
        encoded.push(char::from(HEX[usize::from(byte & 0x0f)]));
    }
    encoded
}

fn create_snapshot(
    request: &RepositoryFreezeRequest,
    target: &Path,
    checkout_paths: &[PathBuf],
) -> Result<()> {
    let active = &request.governance.paths.active_repository;
    let name = target.file_name().context("frozen repository target has no file name")?;
    let staging = target.with_file_name(format!(
        ".{}.partial-{}",
        name.to_string_lossy(),
        std::process::id()
    ));
    ensure!(staging.symlink_metadata().is_err(), "frozen repository staging path exists");
    if let Err(error) = clone_repository(active, &staging) {
        let cleanup = remove_incomplete_snapshot(&staging);
        return Err(error).context(format!(
            "clone frozen repository snapshot{}",
            if cleanup { "" } else { "; incomplete snapshot remains" }
        ));
    }
    if let Err(error) = configure_snapshot(request, &staging, checkout_paths) {
        let cleanup = remove_incomplete_snapshot(&staging);
        return Err(error).context(format!(
            "configure frozen repository snapshot{}",
            if cleanup { "" } else { "; incomplete snapshot remains" }
        ));
    }
    if let Err(error) = verify_existing_freeze(&staging, &request.commit) {
        let cleanup = remove_incomplete_snapshot(&staging);
        return Err(error).context(format!(
            "verify frozen repository snapshot before publication{}",
            if cleanup { "" } else { "; incomplete snapshot remains" }
        ));
    }
    if let Err(error) =
        make_snapshot_read_only(&staging).and_then(|()| verify_read_only_snapshot(&staging))
    {
        let cleanup = remove_incomplete_snapshot(&staging);
        return Err(error).context(format!(
            "secure frozen repository snapshot{}",
            if cleanup { "" } else { "; cleanup failed" }
        ));
    }
    if let Err(error) = std::fs::rename(&staging, target) {
        let cleanup = remove_incomplete_snapshot(&staging);
        return Err(error).with_context(|| {
            format!(
                "publish frozen repository snapshot {}{}",
                target.display(),
                if cleanup { "" } else { "; incomplete snapshot remains" }
            )
        });
    }
    Ok(())
}

fn make_snapshot_read_only(target: &Path) -> Result<()> {
    for entry in WalkDir::new(target).max_open(10).contents_first(true).follow_links(false) {
        let entry =
            entry.with_context(|| format!("walk frozen repository {}", target.display()))?;
        if entry.file_type().is_symlink() {
            continue;
        }
        let metadata = std::fs::symlink_metadata(entry.path()).with_context(|| {
            format!("inspect frozen repository path {}", entry.path().display())
        })?;
        let mut permissions = metadata.permissions();
        permissions.set_mode(permissions.mode() & !0o222);
        std::fs::set_permissions(entry.path(), permissions).with_context(|| {
            format!("remove write permissions from frozen path {}", entry.path().display())
        })?;
    }
    Ok(())
}

fn verify_read_only_snapshot(target: &Path) -> Result<()> {
    for entry in WalkDir::new(target).max_open(10).follow_links(false) {
        let entry =
            entry.with_context(|| format!("walk frozen repository {}", target.display()))?;
        if entry.file_type().is_symlink() {
            continue;
        }
        ensure!(
            std::fs::symlink_metadata(entry.path())?.permissions().mode() & 0o222 == 0,
            "frozen repository path remains writable: {}",
            entry.path().display()
        );
    }
    Ok(())
}

fn clone_repository(active: &Path, staging: &Path) -> Result<()> {
    let output = Command::new("git")
        .args(["clone", "--no-hardlinks", "--no-checkout", "--quiet"])
        .arg(active)
        .arg(staging)
        .output()
        .context("clone self-contained frozen repository")?;
    if !output.status.success() {
        bail!("git clone failed: {}", String::from_utf8_lossy(&output.stderr).trim());
    }
    Ok(())
}

fn configure_snapshot(
    request: &RepositoryFreezeRequest,
    staging: &Path,
    checkout_paths: &[PathBuf],
) -> Result<()> {
    if request.scope != RepositoryFreezeScope::Complete {
        let mut sparse =
            vec!["sparse-checkout".to_string(), "set".to_string(), "--cone".to_string()];
        sparse.extend(checkout_paths.iter().map(|path| path.display().to_string()));
        git(staging, &sparse)?;
    }
    git(staging, &["checkout".to_string(), "--detach".to_string(), request.commit.clone()])?;
    git(staging, &["remote".to_string(), "remove".to_string(), "origin".to_string()])?;
    Ok(())
}

fn verify_existing_freeze(target: &Path, commit: &str) -> Result<()> {
    ensure!(
        git_text(target, &["rev-parse", "HEAD"])? == commit,
        "existing frozen repository snapshot has the wrong commit: {}",
        target.display()
    );
    ensure!(
        git_text(target, &["status", "--porcelain"])?.is_empty(),
        "existing frozen repository snapshot is dirty: {}",
        target.display()
    );
    ensure!(target.join(".git").is_dir(), "frozen repository metadata is not self-contained");
    ensure!(
        !target.join(".git/objects/info/alternates").exists(),
        "frozen repository snapshot depends on alternate object storage"
    );
    Ok(())
}

fn git_text(repository: &Path, arguments: &[&str]) -> Result<String> {
    let arguments = arguments.iter().map(|value| (*value).to_string()).collect::<Vec<_>>();
    let output = git(repository, &arguments)?;
    String::from_utf8(output.stdout)
        .context("Git output is not UTF-8")
        .map(|value| value.trim().to_string())
}

fn git(repository: &Path, arguments: &[String]) -> Result<Output> {
    let output = Command::new("git")
        .arg("-C")
        .arg(repository)
        .args(arguments)
        .output()
        .with_context(|| format!("run git {}", arguments.join(" ")))?;
    if !output.status.success() {
        bail!(
            "git {} failed: {}",
            arguments.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    Ok(output)
}

fn remove_incomplete_snapshot(target: &Path) -> bool {
    if target.symlink_metadata().is_err() {
        return true;
    }
    for entry in WalkDir::new(target)
        .max_open(10)
        .contents_first(true)
        .follow_links(false)
        .into_iter()
        .flatten()
    {
        if entry.file_type().is_symlink() {
            continue;
        }
        if let Ok(metadata) = std::fs::symlink_metadata(entry.path()) {
            let mut permissions = metadata.permissions();
            let owner_mode = if entry.file_type().is_dir() { 0o700 } else { 0o200 };
            permissions.set_mode(permissions.mode() | owner_mode);
            let _ = std::fs::set_permissions(entry.path(), permissions);
        }
    }
    std::fs::remove_dir_all(target).is_ok()
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    use anyhow::{ensure, Context, Result};

    use super::{
        estimated_snapshot_inodes, make_snapshot_read_only, remove_incomplete_snapshot,
        required_freeze_inodes, verify_read_only_snapshot,
    };

    fn git(repository: &std::path::Path, arguments: &[&str]) -> Result<String> {
        let output = Command::new("git").arg("-C").arg(repository).args(arguments).output()?;
        ensure!(
            output.status.success(),
            "git {} failed: {}",
            arguments.join(" "),
            String::from_utf8_lossy(&output.stderr)
        );
        Ok(String::from_utf8(output.stdout)?.trim().to_string())
    }

    #[test]
    fn deep_snapshot_traversal_respects_file_descriptor_limit() -> Result<()> {
        const CHILD_ENV: &str = "BIJUX_TEST_DEEP_SNAPSHOT_CHILD";
        const TEST_NAME: &str = "deep_snapshot_traversal_respects_file_descriptor_limit";
        if std::env::var_os(CHILD_ENV).is_none() {
            let root = tempfile::tempdir()?;
            let output = Command::new("sh")
                .args(["-c", "ulimit -n 64; exec \"$@\"", "sh"])
                .arg(std::env::current_exe()?)
                .args([TEST_NAME, "--nocapture"])
                .env(CHILD_ENV, root.path())
                .output()
                .context("run deep snapshot under a bounded descriptor limit")?;
            let cleaned = remove_incomplete_snapshot(root.path());
            ensure!(cleaned, "remove bounded test snapshot");
            ensure!(
                output.status.success()
                    && String::from_utf8_lossy(&output.stdout).contains("1 passed"),
                "bounded snapshot test failed: {} {}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
            return Ok(());
        }

        let root =
            std::path::PathBuf::from(std::env::var_os(CHILD_ENV).context("missing snapshot path")?);
        let mut leaf = root.clone();
        for _ in 0..100 {
            leaf.push("d");
            std::fs::create_dir(&leaf)?;
        }
        std::fs::write(leaf.join("data"), b"complete")?;
        make_snapshot_read_only(&root)?;
        verify_read_only_snapshot(&root)?;
        ensure!(leaf.join("data").is_file(), "deep snapshot leaf was not retained");
        Ok(())
    }

    #[test]
    fn inode_preflight_preserves_reserve_after_snapshot_materialization() {
        assert_eq!(required_freeze_inodes(1_000, 10_584), 11_584);
        assert_eq!(required_freeze_inodes(u64::MAX, 1), u64::MAX);
    }

    #[test]
    fn inode_estimate_excludes_ignored_runtime_artifacts() -> Result<()> {
        let repository = tempfile::tempdir()?;
        git(repository.path(), &["init", "--quiet"])?;
        git(repository.path(), &["config", "user.name", "Bijux Test"])?;
        git(repository.path(), &["config", "user.email", "test@bijux.invalid"])?;
        std::fs::write(repository.path().join(".gitignore"), "runtime-output/\n")?;
        std::fs::create_dir_all(repository.path().join("src"))?;
        std::fs::write(repository.path().join("src/lib.rs"), "pub fn tracked() {}\n")?;
        git(repository.path(), &["add", ".gitignore", "src/lib.rs"])?;
        git(repository.path(), &["commit", "--quiet", "-m", "fixture"])?;
        let commit = git(repository.path(), &["rev-parse", "HEAD"])?;
        let before = estimated_snapshot_inodes(repository.path(), &commit, &[])?;

        let runtime_output = repository.path().join("runtime-output");
        std::fs::create_dir_all(&runtime_output)?;
        for index in 0..2_000 {
            std::fs::write(runtime_output.join(format!("entry-{index}.json")), "{}\n")?;
        }
        let after = estimated_snapshot_inodes(repository.path(), &commit, &[])
            .context("estimate snapshot with ignored runtime artifacts")?;

        assert_eq!(after, before);
        Ok(())
    }
}
