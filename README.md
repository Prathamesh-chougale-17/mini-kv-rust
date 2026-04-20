# Rust Database Engine Workspace

This repository is a production-oriented Rust workspace for a database engine, organized around subsystem crates and interface-first contracts.

The current state is intentionally skeletal:

- no storage or query execution logic is implemented yet
- subsystem boundaries, traits, configuration types, and bootstrap interfaces are in place
- workspace tooling, structured logging hooks, and error surfaces are ready for implementation

## Architecture

```text
server
├── config / tracing bootstrap / lifecycle orchestration
├── query
├── replication
├── wal
├── memtable
├── sstable
└── storage
```

### Crates

- `storage`: core storage abstractions, write batches, key ranges, and engine traits
- `wal`: write-ahead log interfaces, segment metadata, append/replay contracts
- `memtable`: in-memory write buffer traits and flush boundaries
- `sstable`: immutable table builder/reader/catalog interfaces
- `query`: statement, planning, execution, and catalog traits
- `replication`: replication service, transport, topology, and message contracts
- `server`: configuration, observability, dependency wiring, lifecycle, and process entrypoint

## Cross-Cutting Concerns

- Structured logging uses `tracing` and `tracing-subscriber`
- Typed subsystem errors use `thiserror`
- Top-level bootstrap and application boundaries use `anyhow`
- Configuration is modeled with `serde` and `toml`

## Workspace Layout

```text
.
├── Cargo.toml
├── README.md
├── config/
│   └── database.toml
├── crates/
│   ├── storage/
│   ├── wal/
│   ├── memtable/
│   ├── sstable/
│   ├── query/
│   ├── replication/
│   └── server/
└── justfile
```

## Next Implementation Steps

1. Define shared record encoding, versioning, and checksum policies.
2. Implement WAL append and replay pipelines.
3. Add mutable and immutable memtable implementations.
4. Implement SSTable block format, indexing, and compaction contracts.
5. Wire query planning/execution against storage primitives.
6. Add server bootstrap, config loading, tracing setup, and network APIs.
