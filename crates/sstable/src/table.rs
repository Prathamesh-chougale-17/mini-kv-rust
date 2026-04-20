use std::path::PathBuf;

use storage::{KeyRange, Record};

use crate::Result;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompressionKind {
    None,
    Lz4,
    Zstd,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SstableOptions {
    pub block_size_bytes: usize,
    pub target_file_size_bytes: usize,
    pub compression: CompressionKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableHandle {
    pub id: u64,
    pub level: u8,
    pub path: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableMetadata {
    pub handle: TableHandle,
    pub smallest_key: Option<Vec<u8>>,
    pub largest_key: Option<Vec<u8>>,
    pub entry_count: u64,
}

pub trait SstableIterator: Send {
    fn next(&mut self) -> Result<Option<Record>>;
}

pub trait SstableBuilder: Send {
    fn add(&mut self, record: Record) -> Result<()>;
    fn finish(&mut self) -> Result<TableMetadata>;
}

pub trait SstableReader: Send + Sync {
    fn get(&self, key: &[u8]) -> Result<Option<Record>>;
    fn scan(&self, range: KeyRange) -> Result<Box<dyn SstableIterator>>;
    fn metadata(&self) -> &TableMetadata;
}

pub trait TableCatalog: Send + Sync {
    fn open(&self, handle: TableHandle) -> Result<Box<dyn SstableReader>>;
    fn level_handles(&self, level: u8) -> Result<Vec<TableHandle>>;
}
