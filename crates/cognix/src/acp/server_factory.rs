use crate::acp::server::{AcpProviderFactory, CognixAcpAgent};
use crate::agents::CognixPlatform;
use anyhow::Result;
use std::sync::Arc;
use tracing::info;

pub struct AcpServerFactoryConfig {
    pub builtins: Vec<String>,
    pub data_dir: std::path::PathBuf,
    pub config_dir: std::path::PathBuf,
    pub cognix_platform: CognixPlatform,
}

pub struct AcpServer {
    config: AcpServerFactoryConfig,
}

impl AcpServer {
    pub fn new(config: AcpServerFactoryConfig) -> Self {
        Self { config }
    }

    pub async fn create_agent(&self) -> Result<Arc<CognixAcpAgent>> {
        let config_path = self
            .config
            .config_dir
            .join(crate::config::base::CONFIG_YAML_NAME);
        let config = crate::config::Config::new(&config_path, "cognix")?;

        let cognix_mode = config
            .get_cognix_mode()
            .unwrap_or(crate::config::CognixMode::Auto);
        let disable_session_naming = config.get_cognix_disable_session_naming().unwrap_or(false);

        let provider_factory: AcpProviderFactory =
            Arc::new(move |provider_name, model_config, extensions| {
                Box::pin(async move {
                    crate::providers::create(&provider_name, model_config, extensions).await
                })
            });

        let agent = CognixAcpAgent::new(
            provider_factory,
            self.config.builtins.clone(),
            self.config.data_dir.clone(),
            self.config.config_dir.clone(),
            cognix_mode,
            disable_session_naming,
            self.config.cognix_platform.clone(),
        )
        .await?;
        info!("Created new ACP agent");

        Ok(Arc::new(agent))
    }
}
