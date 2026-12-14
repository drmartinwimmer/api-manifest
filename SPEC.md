# api-manifest Specification

## 1. Purpose

`api-manifest` is a static, AST-driven public API manifest generator and drift detector for Rust crates and workspaces. It extracts a crate's externally visible contract into a version-controlled manifest (`API.md` or `API.json`) and detects unintended additions, removals, or breaking modifications during development and CI.

Unlike tools scoped solely to Rust library symbols, `api-manifest` captures the full external surface of a Rust project across library items, CLI commands, HTTP endpoints, and configuration file schemas.

## 2. Main Goals

- **Unified multi-surface coverage**: Inspect and document all four primary public interfaces of a Rust crate:
  1. **Library API**: Public structs, enums, functions, inherent methods, traits, declarative and procedural macros (including derive macros and helper attributes), type aliases, constants, statics, and re-exports.
  2. **CLI API**: Clap-derived command hierarchies, subcommands, flags, options, positional arguments, defaults, and requiredness.
  3. **HTTP Service API**: HTTP methods, route paths, handlers, and request/response payload signatures declared through Axum router definitions or route attribute macros (including `utoipa::path`).
  4. **Configuration Formats**: Structured configuration files, sections/tables, option keys, value types, and defaults marked with `ConfigFile`.
- **Zero-compilation static analysis**: Extract manifests directly from `Cargo.toml` and Rust source files on stable Rust without requiring nightly `rustdoc` JSON, full compilation, or binary execution.
- **Human-reviewable and machine-checkable manifests**: Generate deterministic GitHub Flavored Markdown (`API.md`) optimized for pull request review, with an optional structured JSON format (`API.json`) for richer semantic diffing.
- **Actionable diagnostics and CI gating**: Emit structured `miette` diagnostics with severity levels, diagnostic codes, remediation help, and manifest source spans; support configurable failure thresholds (`any` vs. `breaking`).
- **Dual-use CLI and minimal library API**: Operate both as a standalone CLI (`api-manifest`) and as a lightweight embeddable Rust library with a deliberately small, stable public API surface.

## 3. Non-Goals

- Full compiler type-checking, trait resolution, macro expansion, or exhaustive Rust semver verification (as provided by compiler-backed tools).
- Runtime introspection of live HTTP servers or executed CLI binaries.
- Automatic refactoring or migration of breaking API changes in source code.

## 4. Operational Contract

### Commands

- **`api-manifest dump`**: Extracts the public API of a target crate and writes the manifest (`API.md` by default, or JSON when `--format json` is specified or the output path ends in `.json`).
- **`api-manifest check`** (also the default action when invoked with no subcommand): Compares active source code against checked-in manifest(s), renders diagnostics (console, JSON, or Markdown), and fails when findings meet the configured `--fail-on` threshold (`any` by default, or `breaking`).

### Manifest Discovery

- When an explicit manifest path is provided, `check` inspects that manifest directly (returning an error if missing).
- When checking the default `API.md` in a directory where no root manifest exists, `check` recursively discovers `API.json` and `API.md` files in subdirectories, skipping hidden directories, `target`, and `node_modules`.
- If both `API.json` and `API.md` exist for the same crate, `API.json` takes precedence for drift checking.

### CLI Exit Codes

| Exit Code | Meaning                                                                   |
| --------- | ------------------------------------------------------------------------- |
| `0`       | Manifest dump succeeded, or drift check passed the `--fail-on` threshold. |
| `1`       | API drift detected that exceeds the `--fail-on` threshold.                |
| `2`       | Operational error (missing path/manifest, I/O error, or parse failure).   |

### Programmatic API

The library exposes a minimal surface centered on:

- `ApiManifest::extract_from_crate` and `ApiManifest::format_markdown` for extraction and rendering.
- `ApiManifest::check_path` returning structured `ApiManifestDiagnostic` values (`miette::Diagnostic`).
- `ApiManifestCommand` for embedding the CLI interface.
- `ConfigFile` (trait and derive macro) for declaring configuration schemas.

## 5. Invariants

1. **Determinism and idempotence**: Running `dump` on unchanged source code always produces byte-identical output. Running `check` immediately after `dump` must report zero drift.
2. **Canonical ordering**: All sections, items, commands, arguments, endpoints, configuration options, and drift findings are sorted deterministically so output never depends on filesystem traversal or hash-map iteration order.
3. **Test-code exclusion**: Items, fields, methods, modules, and structs gated with `#[cfg(test)]` are never included in extracted public manifests.
4. **Breaking-change classification**:
   - **Breaking (`Severity::Error`)**: Any removed public item, command, argument, route, or config section/option; modified library item signatures; newly required CLI arguments without defaults (or optional arguments made required without defaults); changed HTTP request payload types; and changed configuration option value types.
   - **Non-breaking (`Severity::Warning`)**: Newly added public items, optional CLI arguments, HTTP routes, or configuration sections/options; configuration default value changes; and Markdown formatting or metadata-only drift.
5. **Workspace metadata inheritance**: Crate metadata (`version` and `rust-version`) resolves both local `[package]` definitions and `workspace = true` fields inherited from an ancestor `[workspace.package]`.
6. **Self-hosting and minimal public surface**: `api-manifest` dogfoods itself—its own checked-in `API.md` and `Cargo.toml` config schema are validated in CI, and internal extractors, AST visitors, and diff machinery remain crate-private (`pub(crate)`).
7. **Explicit error propagation**: Library and CLI operations propagate errors through typed error enums (`ApiManifestError`, `ManifestError`) without panicking on malformed inputs or missing files.
8. **Lightweight, verified codebase**: Keep dependencies minimal and maintain compliance with formatting (`rustfmt`, `taplo`, `prettier`), strict Clippy lints, Purist AST checks, MSRV compatibility, Nix flake checks, and `cargo audit`.

## 6. Design Decisions

Major architectural choices are recorded in [`decisions/`](decisions/):

- [0001: Static AST Extraction Over `rustdoc` JSON](decisions/0001-static-ast-extraction-over-rustdoc-json.md)
- [0002: Dual Manifest Formats and Direct Markdown Diffing](decisions/0002-dual-manifest-formats-and-direct-markdown-diffing.md)
- [0003: Declarative Config Discovery via `ConfigFile` Trait and Derive Crate](decisions/0003-config-file-trait-and-derive-macro-workspace-crate.md)
- [0004: Adopt `miette::Diagnostic` Directly](decisions/0004-adopt-miette-diagnostics-directly.md)
- [0005: Minimal Public API and Struct-Centric Modules](decisions/0005-minimal-public-api-and-struct-centric-modules.md)
- [0006: Static Re-Export Resolution and Macro Extraction](decisions/0006-reexport-resolution-and-macro-extraction.md)
