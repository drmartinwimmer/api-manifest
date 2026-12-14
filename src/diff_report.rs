use crate::diagnostics::{ApiManifestDiagnostic, NamedSource, SourceSpan};
use std::sync::Arc;

/// Surface category where drift occurred.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
pub(crate) enum DriftSurface {
    Library,
    Cli,
    Http,
    Config,
}

impl std::fmt::Display for DriftSurface {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Library => write!(f, "Library"),
            Self::Cli => write!(f, "CLI"),
            Self::Http => write!(f, "HTTP"),
            Self::Config => write!(f, "Config"),
        }
    }
}

/// A specific API drift finding between active code and checked-in manifest.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub(crate) struct DriftItem {
    pub(crate) surface: DriftSurface,
    pub(crate) name: String,
    pub(crate) detail: String,
    pub(crate) is_breaking: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) old_signature: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) new_signature: Option<String>,
}

impl DriftItem {
    /// Creates a new `DriftItem`.
    pub(crate) fn new(
        surface: DriftSurface,
        name: impl Into<String>,
        detail: impl Into<String>,
        is_breaking: bool,
        old_signature: Option<String>,
        new_signature: Option<String>,
    ) -> Self {
        Self {
            surface,
            name: name.into(),
            detail: detail.into(),
            is_breaking,
            old_signature,
            new_signature,
        }
    }
}

/// Aggregated report of API drift between active code and manifest.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct ApiDriftReport {
    pub(crate) additions: Vec<DriftItem>,
    pub(crate) removals: Vec<DriftItem>,
    pub(crate) modifications: Vec<DriftItem>,
}

impl ApiDriftReport {
    /// Appends an addition drift item to this report.
    pub(crate) fn add_addition(&mut self, item: DriftItem) {
        self.additions.push(item);
    }

    /// Appends a removal drift item to this report.
    pub(crate) fn add_removal(&mut self, item: DriftItem) {
        self.removals.push(item);
    }

    /// Appends a modification drift item to this report.
    pub(crate) fn add_modification(&mut self, item: DriftItem) {
        self.modifications.push(item);
    }

    /// Appends all drift items from `other` into this report.
    pub(crate) fn extend(&mut self, other: Self) {
        self.additions.extend(other.additions);
        self.removals.extend(other.removals);
        self.modifications.extend(other.modifications);
    }

    /// Sorts all drift item categories deterministically.
    pub(crate) fn sort(&mut self) {
        self.additions.sort();
        self.removals.sort();
        self.modifications.sort();
    }

    /// Returns true if there is no drift detected.
    pub(crate) fn is_clean(&self) -> bool {
        self.additions.is_empty() && self.removals.is_empty() && self.modifications.is_empty()
    }

    /// Returns true if any breaking changes were detected.
    #[cfg(test)]
    pub(crate) fn has_breaking_changes(&self) -> bool {
        self.removals.iter().any(|i| i.is_breaking)
            || self.modifications.iter().any(|i| i.is_breaking)
    }

    /// Returns the total number of drifted items.
    #[cfg(test)]
    pub(crate) fn total_drift_count(&self) -> usize {
        self.additions.len() + self.removals.len() + self.modifications.len()
    }

    /// Converts drift items into concrete [`ApiManifestDiagnostic`] findings.
    pub(crate) fn to_diagnostics(
        &self,
        manifest_file: &str,
        manifest_content: &str,
    ) -> Vec<ApiManifestDiagnostic> {
        let source: Arc<str> = Arc::from(manifest_content);
        let manifest = NamedSource::new(manifest_file, source);
        let mut diags = Vec::new();

        for item in &self.removals {
            let span = locate_item_span(manifest_content, item);
            diags.push(ApiManifestDiagnostic::Removal {
                surface: item.surface.to_string(),
                name: item.name.clone(),
                detail: item.detail.clone(),
                manifest: manifest.clone(),
                span,
            });
        }

        for item in &self.modifications {
            let span = locate_item_span(manifest_content, item);
            if item.is_breaking {
                diags.push(ApiManifestDiagnostic::BreakingModification {
                    surface: item.surface.to_string(),
                    name: item.name.clone(),
                    detail: item.detail.clone(),
                    manifest: manifest.clone(),
                    span,
                });
            } else {
                diags.push(ApiManifestDiagnostic::Modification {
                    surface: item.surface.to_string(),
                    name: item.name.clone(),
                    detail: item.detail.clone(),
                    manifest: manifest.clone(),
                    span,
                });
            }
        }

        for item in &self.additions {
            diags.push(ApiManifestDiagnostic::Addition {
                surface: item.surface.to_string(),
                name: item.name.clone(),
                detail: item.detail.clone(),
                manifest: manifest.clone(),
                span: SourceSpan::new(0.into(), 0),
            });
        }

        diags
    }
}

fn locate_item_span(content: &str, item: &DriftItem) -> SourceSpan {
    let candidates = [item.old_signature.as_deref(), Some(item.name.as_str())];
    for candidate in candidates.into_iter().flatten() {
        if !candidate.is_empty()
            && let Some(offset) = content.find(candidate)
        {
            return SourceSpan::new(offset.into(), candidate.len());
        }
    }
    SourceSpan::new(0.into(), 0)
}
