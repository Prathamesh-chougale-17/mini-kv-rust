use storage::{KeyRange, Record, SequenceNumber};

use crate::Result;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemtableOptions {
    pub max_entries: usize,
    pub max_bytes: usize,
    pub mutable_slots: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImmutableMemtable {
    pub id: u64,
    pub min_sequence: SequenceNumber,
    pub max_sequence: SequenceNumber,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlushBatch {
    pub table_id: u64,
    pub records: Vec<Record>,
    pub max_sequence: SequenceNumber,
}

pub trait MemtableIterator: Send {
    fn next(&mut self) -> Result<Option<Record>>;
}

pub trait Memtable: Send + Sync {
    fn upsert(&self, record: Record) -> Result<()>;
    fn get(&self, key: &[u8]) -> Result<Option<Record>>;
    fn scan(&self, range: KeyRange) -> Result<Box<dyn MemtableIterator>>;
    fn freeze(&self) -> Result<ImmutableMemtable>;
    fn flush_batch(&self) -> Result<FlushBatch>;
}
