# 0002: Dual Manifest Formats and Direct Markdown Diffing

**Status:** Accepted

## Context

The primary user-facing artifact of `api-manifest` is a checked-in `API.md` file rendered as GitHub Flavored Markdown so public contract changes are immediately legible in pull request diffs.

Initially, checking drift against `API.md` worked by parsing the Markdown file back into an `ApiManifest` struct and running a structural diff. In practice, round-trip Markdown parsing proved brittle when encountering Rust generic signatures, positional CLI arguments, submodule paths, or minor table-formatting nuances—causing false-positive drift even immediately after `api-manifest dump`.

At the same time, some automation and CI workflows benefit from a lossless, machine-readable manifest capable of full semantic diffing (for example, distinguishing breaking config type changes from non-breaking default value changes).

## Decision

Support two manifest serialization formats with distinct diff strategies:

1. **Markdown (`API.md`, default)**: Treat Markdown as a write-only rendering format rather than a round-trip parse target. During `check`, regenerate Markdown from the active AST and diff normalized Markdown entries directly against the checked-in `API.md` (with line-ending normalization and table cell whitespace normalization).
2. **JSON (`API.json`, opt-in)**: Serialize and deserialize `ApiManifest` losslessly via `serde_json`, enabling full structural semantic diffing across all four surfaces.
3. **Precedence**: When both `API.json` and `API.md` exist side by side for a crate, `check` automatically prefers `API.json`.

## Consequences

- **Guaranteed `dump` → `check` idempotence**: Direct Markdown comparison eliminates parser drift bugs for complex signatures and tables.
- **Readable PR diffs by default**: Teams get clean, aligned GitHub Flavored Markdown in `API.md` without maintaining custom Markdown parsers.
- **Granularity trade-off**: Markdown mode reports removed or added normalized entries (marking removed lines as breaking and added lines as non-breaking, plus a warning for formatting/header-only drift), whereas JSON mode provides richer semantic classification (e.g., distinguishing breaking vs. non-breaking modifications in CLI, HTTP, and Config surfaces).
