# 0006: Static Re-Export Resolution and Macro Extraction

**Status:** Accepted

## Context

Idiomatic Rust libraries frequently organize implementation code in private modules and re-export their public interface at the crate root via `pub use`, or re-export procedural derive macros from a companion `*-derive` path dependency (as `api-manifest` itself does with `ConfigFile`). Likewise, declarative `#[macro_export] macro_rules!` macros are exported at the crate root regardless of whether they are declared in a private submodule.

Naively recording only items declared directly in public modules would either omit re-exported items and inherent methods, reduce facade crates to opaque `pub use` lines, or miss exported macros entirely.

## Decision

1. **Static `pub use` resolution**: When visiting a `pub use` statement, attempt to resolve the target within the crate's `src/` tree or across local `path` dependencies listed in `Cargo.toml` (bounded to a maximum recursion depth of 5 to prevent cycles). Expand resolved targets into their underlying public items—including inherent `impl` methods on re-exported structs/enums—and fall back to a `Reexport` entry only when the target cannot be resolved locally (e.g., external crates such as `miette` or `std`).
2. **Macro and derive extraction**:
   - Scan both public and private modules (excluding `#[cfg(test)]`) for `#[macro_export] macro_rules!` items and record them at the crate root path.
   - Recognize `#[proc_macro]`, `#[proc_macro_attribute]`, and `#[proc_macro_derive(Name, attributes(...))]` functions and categorize them under `Macros` and `Derive Macros`, preserving helper attribute lists in the canonical signature.

## Consequences

- **Accurate facade manifests**: Crates that keep modules private and curate their root exports via `pub use` get complete, signature-level API manifests rather than opaque re-export lists.
- **First-class proc-macro and declarative-macro visibility**: Breaking changes to exported macro names, derive names, or helper attributes are detected in `API.md` and `API.json` (including `api-manifest`'s own `ConfigFile` derive macro).
- **Bounded static scope**: External crates (non-path dependencies) remain documented as explicit `pub use` re-exports without requiring Cargo registry resolution or compilation.
