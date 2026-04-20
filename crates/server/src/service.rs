use anyhow::Result;
use async_trait::async_trait;
use memtable::Memtable;
use query::{Catalog, QueryExecutor, QueryPlanner};
use replication::ReplicationService;
use sstable::TableCatalog;
use storage::StorageEngine;
use wal::WriteAheadLog;

use crate::config::DatabaseConfig;

pub struct EngineModules {
    pub storage: Box<dyn StorageEngine>,
    pub wal: Box<dyn WriteAheadLog>,
    pub memtable: Box<dyn Memtable>,
    pub sstable_catalog: Box<dyn TableCatalog>,
    pub query_planner: Box<dyn QueryPlanner>,
    pub query_executor: Box<dyn QueryExecutor>,
    pub query_catalog: Box<dyn Catalog>,
    pub replication: Box<dyn ReplicationService>,
}

#[async_trait]
pub trait Lifecycle: Send + Sync {
    async fn start(&self) -> Result<()>;
    async fn stop(&self) -> Result<()>;
}

pub trait ServerBuilder: Send + Sync {
    fn build(&self, config: DatabaseConfig, modules: EngineModules) -> Result<Box<dyn Lifecycle>>;
}
