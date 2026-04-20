use std::path::PathBuf;

use crate::{CommitToken, KeyRange, Record, Result, SequenceNumber, WriteBatch};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StorageOptions {
    pub data_dir: PathBuf,
    pub namespace_count_hint: usize,
    pub enable_checksums: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadConsistency {
    Eventual,
    Strong,
    Snapshot(SequenceNumber),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanOptions {
    pub limit: Option<usize>,
    pub reverse: bool,
    pub consistency: ReadConsistency,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checkpoint {
    pub id: String,
    pub highest_sequence: SequenceNumber,
}

pub trait RecordStream: Send {
    fn next(&mut self) -> Result<Option<Record>>;
}

pub trait StorageEngine: Send + Sync {
    fn get(&self, key: &[u8], consistency: ReadConsistency) -> Result<Option<Record>>;
    fn scan(&self, range: KeyRange, options: ScanOptions) -> Result<Box<dyn RecordStream>>;
    fn apply(&self, batch: WriteBatch) -> Result<CommitToken>;
    fn checkpoint(&self) -> Result<Checkpoint>;
    fn shutdown(&self) -> Result<()>;
}
