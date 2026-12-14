# 0005: Minimal Public API and Struct-Centric Modules

**Status:** Accepted

## Context

`api-manifest` serves both as a CLI tool and as a library crate embedded by other Rust tools. Early prototypes exported numerous internal data structures, extractors, free functions, and mutable-slice diff helpers (`&mut Vec<DriftItem>`), which inflated the crate's own `API.md`, coupled consumers to internal representations, and complicated semver maintenance. In addition, splitting `impl` blocks for a type across unrelated modules degraded cohesion and conflicted with `purist` AST architecture rules.

## Decision

1. **Minimal, high-level public API**: Restrict public exports in `src/lib.rs` to the essential entry points (`ApiManifest`, `ApiManifestCommand`, `ApiManifestDiagnostic`, `ApiManifestError`, `ManifestError`, `ConfigFile` trait and derive macro, and core `miette` types). Keep struct fields, extractors, AST visitors, CLI subcommand structs, and internal drift types `pub(crate)`.
2. **Method-first, value-returning APIs**: Prefer associated methods on domain structs (`ApiManifest::extract_from_crate`, `ApiManifest::check_path`, `ApiManifest::format_markdown`, `ApiManifestCommand::run`) over module-level free functions, and return owned `ApiDriftReport` values from internal diff methods instead of mutating caller-supplied buffers.
3. **Struct-centric internal modules**: Organize internal modules around their primary domain structs (`manifest`, `library_api`, `cli_api`, `http_api`, `schema_api`, `diff_report`, `diagnostics`, `commands`, and `extractors`) so each type's implementation stays co-located with its definition.

## Consequences

- **Strong semver stability**: Internal extraction, formatting, and diffing refactors can evolve freely without breaking downstream library users.
- **Concise self-hosted `API.md`**: The crate's own `API.md` remains focused, clear, and easy to review.
- **Clean static hygiene**: Aligns with strict Clippy lints and `purist` AST architecture rules without needing suppressions.
