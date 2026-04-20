use storage::{Key, KeyRange, ReadConsistency, Record, Value};

use crate::Result;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Statement {
    Get {
        namespace: String,
        key: Key,
    },
    Put {
        namespace: String,
        key: Key,
        value: Value,
    },
    Delete {
        namespace: String,
        key: Key,
    },
    Scan {
        namespace: String,
        range: KeyRange,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueryContext {
    pub consistency: ReadConsistency,
    pub trace_id: Option<String>,
    pub deadline_ms: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogicalPlan {
    pub statement: Statement,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanOperator {
    PointLookup,
    RangeScan,
    Mutation,
    Commit,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhysicalPlan {
    pub operators: Vec<PlanOperator>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QueryResult {
    Ack,
    Record(Option<Record>),
    Records(Vec<Record>),
}

pub trait Catalog: Send + Sync {
    fn namespaces(&self) -> Result<Vec<String>>;
    fn validate(&self, statement: &Statement) -> Result<()>;
}

pub trait QueryPlanner: Send + Sync {
    fn logical_plan(&self, statement: Statement, ctx: &QueryContext) -> Result<LogicalPlan>;
    fn physical_plan(&self, plan: LogicalPlan) -> Result<PhysicalPlan>;
}

pub trait QueryExecutor: Send + Sync {
    fn execute(&self, plan: PhysicalPlan, ctx: &QueryContext) -> Result<QueryResult>;
}
