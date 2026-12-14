# 0003: Declarative Config Discovery via `ConfigFile` Trait and Derive Crate

**Status:** Accepted

## Context

Configuration files (`Cargo.toml` tables, application TOML/JSON files, etc.) are a critical part of a tool's public contract, yet in Rust source code they are usually represented as ordinary `serde::Deserialize` structs. Heuristically guessing which `serde` structs correspond to external user-facing configuration files—and which file paths or table headers they map to—would produce noisy false positives and miss nested section structure.

## Decision

Introduce an explicit, declarative contract for configuration file roots:

1. **`ConfigFile` trait**: Expose `pub trait ConfigFile { fn config_file_path() -> &'static str; }` in `api-manifest`.
2. **Companion proc-macro crate (`crates/api-manifest-derive`)**: Provide `#[derive(ConfigFile)]` with helper attributes `#[config_file("path/to/file")]` and optional `#[config_section("section")]`, re-exported from `api-manifest` so callers only depend on one crate.
3. **Static nested schema resolution**: Have the configuration extractor locate structs deriving `ConfigFile` (or carrying `#[config_file]` / `#[config_section]`), recursively resolve nested section structs and `#[serde(flatten)]` fields, and extract keys, value types, `#[serde(rename)]`, `#[serde(default)]` / `#[config(default = "...")]`, and doc comments.
4. **Dogfooding**: Derive `ConfigFile` on `api-manifest`'s own `CargoManifestConfig` (`Cargo.toml`) so its manifest extraction verifies and documents its own `Cargo.toml` schema.

## Consequences

- **Unambiguous schema discovery**: Only explicitly marked configuration roots (and their reachable nested structs) appear in the Configuration Formats section of `API.md`.
- **Clean workspace separation**: Proc-macro dependencies (`proc-macro2`, `syn`, `quote`) stay isolated in `api-manifest-derive`, with workspace versions kept in sync via Release Please linked versions.
- **Opt-in ergonomics**: Crates that want configuration file schemas tracked in `API.md` must add `#[derive(ConfigFile)]` and `#[config_file(...)]` to their configuration root structs.
