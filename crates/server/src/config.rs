use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct DatabaseConfig {
    pub server: ServerConfig,
    pub storage: StorageConfig,
    pub wal: WalConfig,
    pub memtable: MemtableConfig,
    pub sstable: SstableConfig,
    pub query: QueryConfig,
    pub replication: ReplicationConfig,
    pub observability: ObservabilityConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ServerConfig {
    pub bind_address: String,
    pub port: u16,
    pub max_connections: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct StorageConfig {
    pub data_dir: String,
    pub background_flushers: usize,
    pub background_compactors: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct WalConfig {
    pub directory: String,
    pub segment_size_bytes: usize,
    pub sync_policy: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct MemtableConfig {
    pub max_entries: usize,
    pub max_bytes: usize,
    pub immutable_limit: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct SstableConfig {
    pub directory: String,
    pub block_size_bytes: usize,
    pub target_file_size_bytes: usize,
    pub compression: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct QueryConfig {
    pub max_concurrent_queries: usize,
    pub query_timeout_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ReplicationConfig {
    pub node_id: String,
    pub listen_address: String,
    pub peer_addresses: Vec<String>,
    pub mode: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ObservabilityConfig {
    pub service_name: String,
    pub level: String,
    pub json: bool,
}

pub trait ConfigLoader: Send + Sync {
    fn load(&self) -> Result<DatabaseConfig>;
    fn raw(&self) -> Result<toml::Value>;
}
