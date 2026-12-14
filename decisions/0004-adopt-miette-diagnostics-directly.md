# 0004: Adopt `miette::Diagnostic` Directly

**Status:** Accepted

## Context

Earlier versions of `api-manifest` defined custom diagnostic wrapper types (`DiagnosticReport`, `ReportSummary`, custom `Diagnostic`, `Span`, and `Severity` types). Maintaining bespoke diagnostic abstractions duplicated standard Rust error-reporting conventions, limited terminal snippet rendering, and forced downstream callers (such as lint orchestrators or CI tools) to map `api-manifest` types into their own diagnostic models.

## Decision

Adopt `miette::Diagnostic` directly as the public diagnostic interface:

- Define a concrete `ApiManifestDiagnostic` enum deriving `thiserror::Error` and `miette::Diagnostic` with four variants:
  - `Removal` (`api::drift::removal`, `Severity::Error`)
  - `BreakingModification` (`api::drift::modification`, `Severity::Error`)
  - `Modification` (`api::drift::modification`, `Severity::Warning`)
  - `Addition` (`api::drift::addition`, `Severity::Warning`)
- Attach a `NamedSource<Arc<str>>` of the checked-in manifest and a `SourceSpan` locating the drifted entry in that manifest.
- Re-export `miette::{Diagnostic, NamedSource, Severity, SourceSpan}` from the crate root.
- Gate `miette/fancy` behind the `fancy` Cargo feature (enabled by default and declared as `required-features = ["fancy"]` on the `api-manifest` binary target).
- Render console diagnostics via `miette::Report`, JSON diagnostics via `miette::JSONReportHandler`, and Markdown diagnostics via a summary table.

## Consequences

- **Rich, standardized diagnostics**: Terminal output highlights exact locations in `API.md`/`API.json` with diagnostic codes, severities, and actionable remediation help (`api-manifest dump`).
- **Seamless library integration**: Downstream Rust consumers receive standard `miette::Diagnostic` values directly from `ApiManifest::check_path` without adapter boilerplate.
- **Lean optional library footprint**: Library embedders that render diagnostics themselves can disable default features (`default-features = false`) to avoid pulling in `miette/fancy` terminal rendering dependencies.
