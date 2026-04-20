use anyhow::Result;

use crate::config::ConfigLoader;
use crate::service::{EngineModules, Lifecycle, ServerBuilder};

pub async fn bootstrap(
    _loader: &dyn ConfigLoader,
    _builder: &dyn ServerBuilder,
    _modules: EngineModules,
) -> Result<Box<dyn Lifecycle>> {
    todo!("bootstrap sequencing will wire config loading, observability, and subsystem startup");
}

pub async fn run() -> Result<()> {
    todo!("server runtime boot path will be implemented after subsystem implementations exist");
}
