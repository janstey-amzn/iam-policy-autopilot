use std::path::Path;

use super::{LspClient, LspClientOptions, LspError, LspServerConfig};

/// Configuration for the gopls Go language server.
pub struct GoplsConfig;

impl LspServerConfig for GoplsConfig {
    fn binary_name(&self) -> &'static str {
        "gopls"
    }

    fn args(&self) -> &[&str] {
        &["serve"]
    }

    fn language_id(&self) -> &'static str {
        "go"
    }

    /// Settings from `IAM_POLICY_AUTOPILOT_GOPLS_SETTINGS` (a JSON object), if set.
    fn initialization_options(&self) -> Option<serde_json::Value> {
        let raw = std::env::var("IAM_POLICY_AUTOPILOT_GOPLS_SETTINGS").ok()?;
        match serde_json::from_str(&raw) {
            Ok(value) => {
                log::info!("gopls initializationOptions: {value}");
                Some(value)
            }
            Err(e) => {
                log::warn!("Ignoring invalid IAM_POLICY_AUTOPILOT_GOPLS_SETTINGS: {e}");
                None
            }
        }
    }
}

/// Convenience type alias for a gopls LSP client.
pub type GoplsClient = LspClient<GoplsConfig>;

impl GoplsClient {
    /// Create a new gopls LSP client with default options.
    pub async fn create(workspace_root: impl AsRef<Path>) -> Result<Self, LspError> {
        Self::new(GoplsConfig, workspace_root).await
    }

    /// Create a new gopls LSP client with custom options.
    pub async fn create_with_options(
        workspace_root: impl AsRef<Path>,
        options: LspClientOptions,
    ) -> Result<Self, LspError> {
        Self::with_options(GoplsConfig, workspace_root, options).await
    }
}
