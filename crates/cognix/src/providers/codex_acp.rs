use anyhow::Result;
use futures::future::BoxFuture;
use std::collections::HashMap;
use std::path::PathBuf;

use crate::acp::{
    extension_configs_to_mcp_servers, AcpProvider, AcpProviderConfig, ACP_CURRENT_MODEL,
};
use crate::config::search_path::SearchPaths;
use crate::config::{Config, CognixMode};
use crate::model::ModelConfig;
use crate::providers::acp_tooling::{acp_adapter_installed, acp_inventory_identity};
use crate::providers::base::{ProviderDef, ProviderMetadata};
use crate::providers::inventory::InventoryIdentityInput;

const CODEX_ACP_PROVIDER_NAME: &str = "codex-acp";
const CODEX_ACP_DOC_URL: &str = "https://github.com/zed-industries/codex-acp";

pub struct CodexAcpProvider;

impl ProviderDef for CodexAcpProvider {
    type Provider = AcpProvider;

    fn metadata() -> ProviderMetadata {
        ProviderMetadata::new(
            CODEX_ACP_PROVIDER_NAME,
            "Codex CLI",
            "Use cognix with your ChatGPT Plus/Pro subscription via the codex-acp adapter.",
            ACP_CURRENT_MODEL,
            vec![],
            CODEX_ACP_DOC_URL,
            vec![],
        )
        .with_setup_steps(vec![
            "Install the ACP adapter: `npm install -g @zed-industries/codex-acp`",
            "Run `codex` once to authenticate with your OpenAI account",
            "Set in your cognix config file (`~/.config/cognix/config.yaml` on macOS/Linux):\n  COGNIX_PROVIDER: codex-acp\n  COGNIX_MODEL: current",
            "Restart cognix for changes to take effect",
        ])
    }

    fn from_env(
        model: ModelConfig,
        extensions: Vec<crate::config::ExtensionConfig>,
    ) -> BoxFuture<'static, Result<AcpProvider>> {
        Box::pin(async move {
            let config = Config::global();
            // with_npm() includes npm global bin dir (desktop app PATH may not)
            let resolved_command = SearchPaths::builder()
                .with_npm()
                .resolve(CODEX_ACP_PROVIDER_NAME)?;
            let work_dir = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
            let env = vec![];
            let cognix_mode = config.get_cognix_mode().unwrap_or(CognixMode::Auto);
            let mcp_servers = extension_configs_to_mcp_servers(&extensions);

            // fixed cognix mode via -c overrides until session/set-mode works
            let (approval_policy, sandbox_mode) = map_cognix_mode(cognix_mode);
            let mut args = vec![
                "-c".to_string(),
                format!("approval_policy={approval_policy}"),
                "-c".to_string(),
                format!("sandbox_mode={sandbox_mode}"),
            ];

            // Codex sandbox blocks network by default. Enable it when HTTP MCP
            // servers are configured so codex-acp can connect to them.
            let has_http_mcp = mcp_servers
                .iter()
                .any(|s| matches!(s, sacp::schema::McpServer::Http(_)));
            if has_http_mcp {
                args.extend([
                    "-c".to_string(),
                    "sandbox_workspace_write.network_access=true".to_string(),
                ]);
            }

            // Chat and Approve both map to "read-only".
            let mode_mapping = HashMap::from([
                (CognixMode::Auto, "full-access".to_string()),
                (CognixMode::Approve, "read-only".to_string()),
                (CognixMode::SmartApprove, "auto".to_string()),
                (CognixMode::Chat, "read-only".to_string()),
            ]);

            let provider_config = AcpProviderConfig {
                command: resolved_command,
                args,
                env,
                env_remove: vec![],
                work_dir,
                mcp_servers,
                // Disabled until https://github.com/zed-industries/codex-acp/issues/179 is fixed.
                session_mode_id: None,
                mode_mapping,
                notification_callback: None,
            };

            let metadata = Self::metadata();
            AcpProvider::connect(metadata.name, model, cognix_mode, provider_config).await
        })
    }

    fn supports_inventory_refresh() -> bool {
        true
    }

    fn inventory_identity() -> Result<InventoryIdentityInput> {
        acp_inventory_identity(CODEX_ACP_PROVIDER_NAME, CODEX_ACP_PROVIDER_NAME)
    }

    fn inventory_configured() -> bool {
        acp_adapter_installed(CODEX_ACP_PROVIDER_NAME)
    }
}

// Codex sandbox scope determines what needs approval: operations within the
// sandbox are auto-approved, operations outside it trigger on-request prompts.
// So Approve uses read-only sandbox to force write approvals through cognix.
fn map_cognix_mode(cognix_mode: CognixMode) -> (&'static str, &'static str) {
    match cognix_mode {
        CognixMode::Auto => ("never", "danger-full-access"),
        CognixMode::SmartApprove => ("on-request", "workspace-write"),
        CognixMode::Approve => ("on-request", "read-only"),
        CognixMode::Chat => ("never", "read-only"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use test_case::test_case;

    #[test_case(CognixMode::Auto, "never", "danger-full-access")]
    #[test_case(CognixMode::SmartApprove, "on-request", "workspace-write")]
    #[test_case(CognixMode::Approve, "on-request", "read-only")]
    #[test_case(CognixMode::Chat, "never", "read-only")]
    fn test_map_cognix_mode(mode: CognixMode, expected_approval: &str, expected_sandbox: &str) {
        let (approval, sandbox) = map_cognix_mode(mode);
        assert_eq!(approval, expected_approval);
        assert_eq!(sandbox, expected_sandbox);
    }
}
