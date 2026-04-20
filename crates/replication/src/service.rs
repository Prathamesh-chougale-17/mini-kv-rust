use async_trait::async_trait;
use wal::{LogSequenceNumber, WalEntry};

use crate::Result;

pub type NodeId = String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReplicationRole {
    Leader,
    Follower,
    Candidate,
    Learner,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeerState {
    pub node_id: NodeId,
    pub role: ReplicationRole,
    pub matched_lsn: LogSequenceNumber,
    pub next_lsn: LogSequenceNumber,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReplicationPayload {
    AppendEntries {
        from_lsn: LogSequenceNumber,
        entries: Vec<WalEntry>,
    },
    Heartbeat {
        commit_lsn: LogSequenceNumber,
    },
    Snapshot {
        table_ids: Vec<u64>,
    },
    VoteRequest {
        term: u64,
    },
    VoteResponse {
        term: u64,
        granted: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplicationMessage {
    pub from: NodeId,
    pub to: NodeId,
    pub payload: ReplicationPayload,
}

#[async_trait]
pub trait ReplicaTransport: Send + Sync {
    async fn send(&self, message: ReplicationMessage) -> Result<()>;
    async fn broadcast(&self, message: &ReplicationMessage) -> Result<()>;
}

pub trait TopologyProvider: Send + Sync {
    fn peers(&self) -> Result<Vec<PeerState>>;
    fn local_node(&self) -> Result<NodeId>;
}

#[async_trait]
pub trait ReplicationService: Send + Sync {
    async fn start(&self) -> Result<()>;
    async fn stop(&self) -> Result<()>;
    async fn publish(&self, message: ReplicationMessage) -> Result<()>;
    async fn apply_commit_index(&self, lsn: LogSequenceNumber) -> Result<()>;
}
