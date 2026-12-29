# Changelog

### [#281](https://github.com/bijux/bijux-genomics/pull/281) — consolidate dependency updates

- Update Rust dependencies and preserve bounded directory traversal with WalkDir 3.
- Adopt the accepted shared workflow and component revision while retaining the documentation pin.

### [#271](https://github.com/bijux/bijux-genomics/pull/271) — qualify genomics dependencies

- Update Rust data-processing and documentation dependencies and patch identified JSON and URL advisories.
- Adopt the accepted shared workflow and documentation authority.

## Unreleased

### Changed

- Qualify Material 9.8.1 and compatible Syn, TOML, Flate2 and UUID patches;
  consume accepted shared workflow action pins while preserving the independent
  documentation publication source ([#211](https://github.com/bijux/bijux-genomics/pull/211)).

- Qualify Syn 3, SQLite 0.41, Parquet/Arrow 60.1 and ZIP 9.4 dependency updates,
  remove the Arrow run-end array soundness advisory, and adopt accepted installer
  action pins and glightbox 0.5.3.

- Patch the ZIP dual-header parser differential ([GHSA-m665-v7pm-7grj](https://github.com/advisories/GHSA-m665-v7pm-7grj)) with ZIP 9.1.3 and Typed Path 0.13; qualify SnpEff asset extraction and archive path traversal refusals.

- Qualify compatible Rust dependency patches and current Autorefs while keeping
  the Noodles type family and admitted Material templates consistent.
- Patch certificate verification, Zstandard compression and asynchronous runtime
  safety; consume accepted shared documentation security and workflow action pins.

- Verify the complete native and Python test lanes through a build-once archive, independently rooted CI partitions and exact final coverage; reshape crate and CLI ownership and retain meaningful test contracts ([#175](https://github.com/bijux/bijux-genomics/pull/175)).

- Preserve compatible compilation caches across CI runs while rebuilding and validating every source-bound test archive ([#175](https://github.com/bijux/bijux-genomics/pull/175)).

- Derive selected HPC jobs once within each readiness assessment while preserving provider diagnostics, output admission and fresh validation against governed inputs ([#175](https://github.com/bijux/bijux-genomics/pull/175)).

- Adopt accepted reader preference recovery, inert native search, truthful clipboard feedback, patched publication dependencies and authenticated workflow actions for source readiness while retaining local MathJax assets ([#163](https://github.com/bijux/bijux-genomics/pull/163)).

- Retain the admitted documentation renderer and MathJax assets while adopting the canonical bounded manual publication workflow and independently checked governance components ([#162](https://github.com/bijux/bijux-genomics/pull/162)).

- Qualify source-bound manual documentation publication with a frozen Linux media renderer, reviewed local MathJax assets and exact repository source links ([#161](https://github.com/bijux/bijux-genomics/pull/161)).

### Fixed

- Patch QUIC Retry-token, stream-limit and truncated-datagram vulnerabilities
  with Quinn Proto 0.11.19 and Quinn UDP 0.5.16 in the optional transport lock
  ([#211](https://github.com/bijux/bijux-genomics/pull/211)).

- Keep parallel FASTQ jobs running when a peer removes an atomic-write file during the large-file scan; retain oversized-file refusal and report other filesystem errors.

- Preserve doctest coverage in `make github-all` by mapping the hosted test graph to the complete local native, doctest and Python gate ([#177](https://github.com/bijux/bijux-genomics/pull/177)).

- Keep compiler host probes inside their minimal-toolchain fixtures so caller toolchain component installation cannot prevent stale-artifact checks ([#176](https://github.com/bijux/bijux-genomics/pull/176)).

- Bind Make gates to current compiled products and pinned runtime dependencies, keep developer preflight valid on Python 3.13, prepare archive extraction roots, and propagate report sink failures. Upgrade ZIP to 9.0.4 to address security advisories and reject database archive paths outside their staging directory ([#175](https://github.com/bijux/bijux-genomics/pull/175)).

- Resolve relocated CLI executables, isolate fixture toolchains and Git histories, and preserve schema and native path behavior across CI environments ([#175](https://github.com/bijux/bijux-genomics/pull/175)).

- Upgrade the HTTP/3 transport to `quinn-proto 0.11.18` to resolve five QUIC security advisories without suppressing the dependency audit ([#162](https://github.com/bijux/bijux-genomics/pull/162)).
