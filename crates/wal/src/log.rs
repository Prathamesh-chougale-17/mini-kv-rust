use std::path::PathBuf;

use storage::Record;

use crate::Result;

pub type LogSequenceNumber = u64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DurabilityLevel {
    Memory,
    Flush,
    Fsync,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WalEntry {
    Mutation(Record),
    Barrier { epoch: u64 },
    Checkpoint { checkpoint_id: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WalAppendRequest {
    pub entries: Vec<WalEntry>,
    pub durability: DurabilityLevel,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WalSegment {
    pub id: u64,
    pub path: PathBuf,
    pub starting_lsn: LogSequenceNumber,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WalEnvelope {
    pub lsn: LogSequenceNumber,
    pub entry: WalEntry,
}

pub trait WalReader: Send {
    fn next(&mut self) -> Result<Option<WalEnvelope>>;
}

pub trait WriteAheadLog: Send + Sync {
    fn append(&self, request: WalAppendRequest) -> Result<LogSequenceNumber>;
    fn reader(&self, from: LogSequenceNumber) -> Result<Box<dyn WalReader>>;
    fn rotate(&self) -> Result<WalSegment>;
    fn sync(&self, durability: DurabilityLevel) -> Result<()>;
}
