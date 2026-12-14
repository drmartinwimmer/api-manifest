use clap::ValueEnum;
pub use miette::{Diagnostic, NamedSource, Severity, SourceSpan};
use miette::{JSONReportHandler, Report};
use serde::{Deserialize, Serialize};
use std::io::{self, Write};
use std::sync::Arc;

/// Output format for reports and manifests.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, ValueEnum, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum OutputFormat {
    /// Human-readable console output
    #[default]
    Console,
    /// Machine-readable JSON output
    Json,
    /// GitHub-Flavored Markdown output
    Markdown,
}

/// Concrete [`miette::Diagnostic`] enum for API drift findings produced by `api-manifest`.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, miette::Diagnostic)]
pub enum ApiManifestDiagnostic {
    /// A public API item was removed relative to the checked-in manifest.
    #[error("Public {surface} item '{name}' was removed: {detail}")]
    #[diagnostic(
        code(api::drift::removal),
        severity(Error),
        help("Update API manifest via 'api-manifest dump' if this removal was intentional")
    )]
    Removal {
        surface: String,
        name: String,
        detail: String,
        #[source_code]
        manifest: NamedSource<Arc<str>>,
        #[label]
        span: SourceSpan,
    },

    /// A public API item underwent a breaking modification relative to the checked-in manifest.
    #[error("Public {surface} item '{name}' modified: {detail}")]
    #[diagnostic(
        code(api::drift::modification),
        severity(Error),
        help("Update API manifest via 'api-manifest dump' to reflect signature changes")
    )]
    BreakingModification {
        surface: String,
        name: String,
        detail: String,
        #[source_code]
        manifest: NamedSource<Arc<str>>,
        #[label]
        span: SourceSpan,
    },

    /// A public API item underwent a non-breaking modification relative to the checked-in manifest.
    #[error("Public {surface} item '{name}' modified: {detail}")]
    #[diagnostic(
        code(api::drift::modification),
        severity(Warning),
        help("Update API manifest via 'api-manifest dump' to reflect signature changes")
    )]
    Modification {
        surface: String,
        name: String,
        detail: String,
        #[source_code]
        manifest: NamedSource<Arc<str>>,
        #[label]
        span: SourceSpan,
    },

    /// A new public API item was added relative to the checked-in manifest.
    #[error("New public {surface} item '{name}' added: {detail}")]
    #[diagnostic(
        code(api::drift::addition),
        severity(Warning),
        help("Run 'api-manifest dump' to commit newly introduced API items into API.md")
    )]
    Addition {
        surface: String,
        name: String,
        detail: String,
        #[source_code]
        manifest: NamedSource<Arc<str>>,
        #[label]
        span: SourceSpan,
    },
}

/// Renders a slice of API drift diagnostics to the given writer in the requested format.
pub(crate) fn render_diagnostics(
    diagnostics: &[ApiManifestDiagnostic],
    format: OutputFormat,
    writer: &mut dyn Write,
) -> io::Result<()> {
    match format {
        OutputFormat::Console => render_console(diagnostics, writer),
        OutputFormat::Json => render_json(diagnostics, writer),
        OutputFormat::Markdown => render_markdown(diagnostics, writer),
    }
}

fn render_console(diagnostics: &[ApiManifestDiagnostic], writer: &mut dyn Write) -> io::Result<()> {
    if diagnostics.is_empty() {
        return writeln!(writer, "No issues found.");
    }

    for diag in diagnostics {
        writeln!(writer, "{:?}", Report::new(diag.clone()))?;
    }
    Ok(())
}

fn render_json(diagnostics: &[ApiManifestDiagnostic], writer: &mut dyn Write) -> io::Result<()> {
    let handler = JSONReportHandler::new();
    write!(writer, "[")?;
    for (idx, diag) in diagnostics.iter().enumerate() {
        if idx > 0 {
            write!(writer, ",")?;
        }
        let mut entry = String::new();
        handler
            .render_report(&mut entry, diag)
            .map_err(io::Error::other)?;
        write!(writer, "{entry}")?;
    }
    writeln!(writer, "]")
}

fn render_markdown(
    diagnostics: &[ApiManifestDiagnostic],
    writer: &mut dyn Write,
) -> io::Result<()> {
    writeln!(writer, "# Diagnostic Report\n")?;
    if diagnostics.is_empty() {
        return writeln!(writer, "No issues found.");
    }

    writeln!(
        writer,
        "| Severity | Rule | Location | Message | Suggestion |"
    )?;
    writeln!(writer, "| --- | --- | --- | --- | --- |")?;

    for diag in diagnostics {
        let (ApiManifestDiagnostic::Removal { manifest, .. }
        | ApiManifestDiagnostic::BreakingModification { manifest, .. }
        | ApiManifestDiagnostic::Modification { manifest, .. }
        | ApiManifestDiagnostic::Addition { manifest, .. }) = diag;

        let severity = diag.severity().unwrap_or(Severity::Warning);
        let code = diag
            .code()
            .map(|c| c.to_string())
            .unwrap_or_else(|| "api::drift".to_string());
        let location = if manifest.name().is_empty() {
            "-".to_string()
        } else {
            format!("`{}`", manifest.name())
        };
        let message = diag.to_string().replace('|', "\\|").replace('\n', " ");
        let help = match diag.help().map(|h| h.to_string()) {
            Some(text) => format!("`{}`", text.replace('|', "\\|").replace('\n', " ")),
            None => "-".to_string(),
        };

        writeln!(
            writer,
            "| {severity:?} | `{code}` | {location} | {message} | {help} |"
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use googletest::prelude::*;

    fn sample_manifest() -> NamedSource<Arc<str>> {
        let text: Arc<str> = Arc::from(
            "# Public API Manifest: demo (v0.1.0)\n\n- `pub fn old_fn()`\n- `pub fn compute(x: i32)`\n",
        );
        NamedSource::new("API.md", text)
    }

    #[googletest::test]
    fn api_manifest_diagnostic_exposes_miette_metadata() -> Result<(), Box<dyn std::error::Error>> {
        let manifest = sample_manifest();
        let span = SourceSpan::new(38.into(), 19);

        let removal = ApiManifestDiagnostic::Removal {
            surface: "Library".to_string(),
            name: "old_fn".to_string(),
            detail: "Removed".to_string(),
            manifest: manifest.clone(),
            span,
        };
        expect_that!(
            removal.code().map(|c| c.to_string()),
            some(eq("api::drift::removal"))
        );
        expect_that!(removal.severity(), some(eq(Severity::Error)));
        expect_that!(
            removal.help().map(|h| h.to_string()),
            some(contains_substring("api-manifest dump"))
        );
        let source_code = removal.source_code().ok_or("source_code missing")?;
        let contents = source_code.read_span(&span, 0, 0)?;
        expect_that!(contents.name(), some(eq("API.md")));
        let labels: Vec<_> = removal.labels().ok_or("labels missing")?.collect();
        expect_that!(labels.len(), eq(1));

        let breaking_mod = ApiManifestDiagnostic::BreakingModification {
            surface: "Library".to_string(),
            name: "compute".to_string(),
            detail: "Signature changed".to_string(),
            manifest: manifest.clone(),
            span,
        };
        expect_that!(
            breaking_mod.code().map(|c| c.to_string()),
            some(eq("api::drift::modification"))
        );
        expect_that!(breaking_mod.severity(), some(eq(Severity::Error)));

        let non_breaking_mod = ApiManifestDiagnostic::Modification {
            surface: "Config".to_string(),
            name: "timeout".to_string(),
            detail: "Default changed".to_string(),
            manifest: manifest.clone(),
            span: SourceSpan::new(0.into(), 0),
        };
        expect_that!(
            non_breaking_mod.code().map(|c| c.to_string()),
            some(eq("api::drift::modification"))
        );
        expect_that!(non_breaking_mod.severity(), some(eq(Severity::Warning)));

        let addition = ApiManifestDiagnostic::Addition {
            surface: "HTTP".to_string(),
            name: "GET /health".to_string(),
            detail: "New endpoint".to_string(),
            manifest,
            span: SourceSpan::new(0.into(), 0),
        };
        expect_that!(
            addition.code().map(|c| c.to_string()),
            some(eq("api::drift::addition"))
        );
        expect_that!(addition.severity(), some(eq(Severity::Warning)));
        Ok(())
    }

    #[googletest::test]
    fn render_console_empty_diagnostics_reports_no_issues() -> Result<(), Box<dyn std::error::Error>>
    {
        let mut buffer = Vec::new();
        render_diagnostics(&[], OutputFormat::Console, &mut buffer)?;
        let output = String::from_utf8(buffer)?;
        expect_that!(output, contains_substring("No issues found."));
        Ok(())
    }

    #[googletest::test]
    fn render_console_diagnostics_includes_code_message_and_manifest()
    -> Result<(), Box<dyn std::error::Error>> {
        let diags = vec![ApiManifestDiagnostic::Removal {
            surface: "Library".to_string(),
            name: "old_fn".to_string(),
            detail: "Removed from manifest".to_string(),
            manifest: sample_manifest(),
            span: SourceSpan::new(41.into(), 15),
        }];

        let mut buffer = Vec::new();
        render_diagnostics(&diags, OutputFormat::Console, &mut buffer)?;
        let output = String::from_utf8(buffer)?;
        expect_that!(output, contains_substring("api::drift::removal"));
        expect_that!(output, contains_substring("old_fn"));
        #[cfg(feature = "fancy")]
        expect_that!(output, contains_substring("API.md"));
        expect_that!(output, contains_substring("api-manifest dump"));
        Ok(())
    }

    #[googletest::test]
    fn render_json_outputs_valid_miette_json_array() -> Result<(), Box<dyn std::error::Error>> {
        let diags = vec![
            ApiManifestDiagnostic::Removal {
                surface: "Library".to_string(),
                name: "old_fn".to_string(),
                detail: "Removed".to_string(),
                manifest: sample_manifest(),
                span: SourceSpan::new(41.into(), 15),
            },
            ApiManifestDiagnostic::Addition {
                surface: "Library".to_string(),
                name: "new_fn".to_string(),
                detail: "Added".to_string(),
                manifest: sample_manifest(),
                span: SourceSpan::new(0.into(), 0),
            },
        ];

        let mut buffer = Vec::new();
        render_diagnostics(&diags, OutputFormat::Json, &mut buffer)?;
        let parsed: serde_json::Value = serde_json::from_slice(&buffer)?;

        let items = parsed.as_array().ok_or("expected JSON array")?;
        expect_that!(items.len(), eq(2));

        let first = items.first().ok_or("first diagnostic missing")?;
        expect_that!(
            first.get("code").and_then(|v| v.as_str()),
            some(eq("api::drift::removal"))
        );
        expect_that!(
            first.get("severity").and_then(|v| v.as_str()),
            some(eq("error"))
        );
        expect_that!(
            first.get("filename").and_then(|v| v.as_str()),
            some(eq("API.md"))
        );

        let second = items.get(1).ok_or("second diagnostic missing")?;
        expect_that!(
            second.get("code").and_then(|v| v.as_str()),
            some(eq("api::drift::addition"))
        );
        expect_that!(
            second.get("severity").and_then(|v| v.as_str()),
            some(eq("warning"))
        );
        Ok(())
    }

    #[googletest::test]
    fn render_json_empty_diagnostics_outputs_empty_array() -> Result<(), Box<dyn std::error::Error>>
    {
        let mut buffer = Vec::new();
        render_diagnostics(&[], OutputFormat::Json, &mut buffer)?;
        let parsed: serde_json::Value = serde_json::from_slice(&buffer)?;

        expect_that!(parsed.as_array().map(Vec::len), some(eq(0)));
        Ok(())
    }

    #[googletest::test]
    fn render_markdown_empty_diagnostics_outputs_clean_markdown()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut buffer = Vec::new();
        render_diagnostics(&[], OutputFormat::Markdown, &mut buffer)?;
        let output = String::from_utf8(buffer)?;
        expect_that!(output, contains_substring("# Diagnostic Report"));
        expect_that!(output, contains_substring("No issues found."));
        Ok(())
    }

    #[googletest::test]
    fn render_markdown_diagnostics_outputs_table() -> Result<(), Box<dyn std::error::Error>> {
        let diags = vec![ApiManifestDiagnostic::Removal {
            surface: "Library".to_string(),
            name: "old_fn".to_string(),
            detail: "Removed".to_string(),
            manifest: sample_manifest(),
            span: SourceSpan::new(41.into(), 15),
        }];

        let mut buffer = Vec::new();
        render_diagnostics(&diags, OutputFormat::Markdown, &mut buffer)?;
        let output = String::from_utf8(buffer)?;
        expect_that!(
            output,
            contains_substring("| Severity | Rule | Location | Message | Suggestion |")
        );
        expect_that!(
            output,
            contains_substring(
                "| Error | `api::drift::removal` | `API.md` | Public Library item 'old_fn' was removed: Removed |"
            )
        );
        Ok(())
    }
}
