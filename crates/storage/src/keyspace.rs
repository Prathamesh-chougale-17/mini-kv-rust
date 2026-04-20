pub type Key = Vec<u8>;
pub type Value = Vec<u8>;
pub type NamespaceName = String;
pub type SequenceNumber = u64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub namespace: NamespaceName,
    pub key: Key,
    pub value: Option<Value>,
    pub sequence: SequenceNumber,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyRange {
    pub start: Option<Key>,
    pub end: Option<Key>,
    pub inclusive_start: bool,
    pub inclusive_end: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MutationKind {
    Put,
    Delete,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WriteOperation {
    Put(Record),
    Delete {
        namespace: NamespaceName,
        key: Key,
        sequence: SequenceNumber,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct WriteBatch {
    pub operations: Vec<WriteOperation>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitToken {
    pub sequence: SequenceNumber,
}
