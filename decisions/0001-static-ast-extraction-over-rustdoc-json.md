# 0001: Static AST Extraction Over `rustdoc` JSON

**Status:** Accepted

## Context

`api-manifest` needs to extract a crate's public API surface quickly and reliably across local development, CI pipelines, and programmatic library consumers. Three primary extraction strategies exist in the Rust ecosystem:

1. **`rustdoc` JSON output**: Accurate compiler-level type and trait resolution, but historically tied to nightly toolchains, unstable JSON schemas, and full crate compilation (including building dependencies). It also only covers Rust library symbols—not CLI flags, HTTP routes, or configuration file schemas.
2. **Runtime introspection**: Executing compiled binaries (e.g., inspecting `clap::CommandFactory` or mounting HTTP routers), which requires compiling and executing arbitrary target code and cannot easily run as a generic static check across workspaces.
3. **Static AST analysis**: Parsing `Cargo.toml` with `toml`/`serde` and inspecting Rust source files directly with `syn`.

## Decision

Extract all four API surfaces—Library, CLI, HTTP, and Configuration—statically from `Cargo.toml` and `syn`-parsed Rust ASTs, without compiling or executing target crates.

To bridge common cross-file patterns statically:

- Parse `Cargo.toml` via the official `toml` crate and `serde`, walking ancestor directories to resolve `workspace = true` metadata inheritance.
- Index local crate and sibling workspace `src/` directories when resolving Clap `#[command(flatten)]` and `#[command(subcommand)]` types.
- Follow local module trees and path-dependency re-exports statically.

## Consequences

- **Stable, fast, zero-compilation execution**: Runs on stable Rust (MSRV 1.88+) in milliseconds without compiling dependencies or executing untrusted code.
- **Unified multi-surface support**: Library items, Clap derive hierarchies, Axum/attribute-macro HTTP routes, and `ConfigFile` schemas are all extracted through a single static pipeline.
- **Known static analysis boundaries**: Items synthesized purely by external macros (other than recognized patterns such as Clap, HTTP route attributes, and `ConfigFile`), complex compiler type inference, and cross-crate external glob re-exports are outside static AST visibility.
