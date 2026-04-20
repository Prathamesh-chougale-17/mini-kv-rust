use anyhow::Result;
use tracing::Level;
use tracing_subscriber::EnvFilter;

use crate::config::ObservabilityConfig;

pub trait TracingBootstrap: Send + Sync {
    fn initialize(&self, config: &ObservabilityConfig) -> Result<()>;
    fn build_filter(&self, config: &ObservabilityConfig) -> Result<EnvFilter>;
    fn reload_level(&self, level: Level) -> Result<()>;
}
