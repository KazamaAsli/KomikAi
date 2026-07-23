# 🔄 Komik AI — Sync Design

> **Version:** 1.0.0-rc1  
> **Status:** Blueprint / Design Phase  
> **Last Updated:** July 2026

---

## Table of Contents

1. [Sync Architecture Overview](#sync-architecture-overview)
2. [Offline-First Design](#offline-first-design)
3. [Local Sync Database](#local-sync-database)
4. [Sync Algorithm](#sync-algorithm)
5. [Sync State Machine](#sync-state-machine)
6. [Conflict Resolution](#conflict-resolution)
7. [Bidirectional Sync Flow](#bidirectional-sync-flow)
8. [Delta-Based Synchronization](#delta-based-synchronization)
9. [Performance Considerations](#performance-considerations)

---

## Sync Architecture Overview

```
┌──────────────────────────────────────────────────────────────────┐
│                       DESKTOP CLIENT                             │
│  ┌────────────────────────────────────────────────────────────┐  │
│  │                    Sync Service (Rust)                      │  │
│  │  ┌─────────┐  ┌─────────┐  ┌─────────┐  ┌──────────────┐ │  │
│  │  │ Sync    │  │ Conflict│  │ Queue   │  │ Sync HTTP    │ │  │
│  │  │ Manager │◄─►│Resolver │◄─►│ Manager │◄─►│ Client       │ │  │
│  │  └────┬────┘  └─────────┘  └────┬────┘  └──────┬───────┘ │  │
│  │       │                         │               │         │  │
│  │  ┌────▼─────────────────────────▼───────────────▼────┐    │  │
│  │  │              Local Sync Database (SQLite)         │    │  │
│  │  │  ┌──────────┐ ┌──────────┐ ┌──────────────────┐  │    │  │
│  │  │  │ Pending  │ │ Sync     │ │ Conflict Log     │  │    │  │
│  │  │  │ Changes  │ │ Metadata │ │                  │  │    │  │
│  │  │  └──────────┘ └──────────┘ └──────────────────┘  │    │  │
│  │  └──────────────────────────────────────────────────┘    │  │
│  └────────────────────────────────────────────────────────────┘  │
└──────────────────────────────────────────────────────────────────┘
                              │
                    HTTPS / WSS │
                              │
┌─────────────────────────────┼──────────────────────────────────┐
│                             ▼                                  │
│                    CLOUD SYNC SERVICE                          │
│  ┌───────────────┐  ┌───────────────┐  ┌──────────────────┐   │
│  │ Auth Service  │  │ Sync Service  │  │ Storage Service  │   │
│  └───────┬───────┘  └───────┬───────┘  └────────┬─────────┘   │
│          │                  │                    │             │
│  ┌───────▼───────┐  ┌───────▼───────┐  ┌────────▼─────────┐   │
│  │ PostgreSQL   │  │  Redis Queue  │  │    S3/MinIO      │   │
│  │ (User Data)  │  │  (Async Jobs) │  │  (File Storage)  │   │
│  └───────────────┘  └───────────────┘  └──────────────────┘   │
└──────────────────────────────────────────────────────────────────┘
```

---

## Offline-First Design

Komik AI menggunakan arsitektur **offline-first**: aplikasi harus berfungsi penuh tanpa koneksi internet. Sinkronisasi terjadi di latar belakang saat koneksi tersedia.

### Design Principles

| Prinsip | Implementasi |
|---------|--------------|
| **Local is Truth** | Semua data disimpan dan dioperasikan secara lokal terlebih dahulu |
| **Background Sync** | Sinkronisasi berjalan di thread terpisah tanpa mengganggu UX |
| **No Lockout** | Fitur aplikasi tidak pernah diblokir karena tidak ada koneksi |
| **Batched Ops** | Perubahan dikumpulkan dan dikirim dalam batch |
| **Resilient** | Retry dengan exponential backoff, tidak ada data yang hilang |

### Connection States

```
┌──────────────────────────────────────────────────────┐
│                  CONNECTION STATES                    │
│                                                       │
│  ONLINE ──────────────────────────────────────────┐   │
│    │ Connected to server, sync is active          │   │
│    └──────────────────────────────────────────────┘   │
│                                                       │
│  OFFLINE ─────────────────────────────────────────┐   │
│    │ No connection, changes queued locally         │   │
│    │ Queue persisted to SQLite (crash-safe)        │   │
│    └──────────────────────────────────────────────┘   │
│                                                       │
│  RECONNECTING ───────────────────────────────────┐   │
│    │ Connection regained, processing queue        │   │
│    │ Exponential backoff: 1s → 2s → 4s → 8s ...  │   │
│    │ Max delay: 5 minutes                         │   │
│    └──────────────────────────────────────────────┘   │
└──────────────────────────────────────────────────────┘
```

---

## Local Sync Database

New tables added to the local SQLite database for sync management:

### Pending Changes Table
```sql
-- Track all local changes that need to be synced to server
CREATE TABLE IF NOT EXISTS sync_pending_changes (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    entity_type     TEXT NOT NULL,  -- 'book', 'bookmark', 'progress', 'setting'
    entity_id       INTEGER NOT NULL,  -- reference to local entity
    action          TEXT NOT NULL CHECK(action IN ('create', 'update', 'delete')),
    payload_json    TEXT NOT NULL,  -- serialized entity snapshot
    created_at      TEXT NOT NULL DEFAULT (datetime('now')),
    retry_count     INTEGER DEFAULT 0,
    last_error      TEXT,
    status          TEXT DEFAULT 'pending' CHECK(status IN ('pending', 'syncing', 'synced', 'failed')),
    synced_at       TEXT
);

CREATE INDEX idx_sync_pending_status ON sync_pending_changes(status);
CREATE INDEX idx_sync_pending_entity ON sync_pending_changes(entity_type, entity_id);
CREATE INDEX idx_sync_pending_created ON sync_pending_changes(created_at);
```

### Sync Metadata Table
```sql
-- Track sync timestamps per entity type
CREATE TABLE IF NOT EXISTS sync_metadata (
    entity_type     TEXT PRIMARY KEY,  -- 'book', 'bookmark', 'progress', 'setting'
    last_sync_at    TEXT NOT NULL,  -- last successful sync timestamp
    last_server_sync_at TEXT,  -- server's last known change timestamp
    version         INTEGER DEFAULT 0
);

-- Device identity (stored once)
CREATE TABLE IF NOT EXISTS sync_device (
    key             TEXT PRIMARY KEY,
    value           TEXT NOT NULL
);
-- Keys: device_id, device_name, device_type, public_key, last_server_sync
```

### Conflict Log Table
```sql
-- Log resolved conflicts for user review
CREATE TABLE IF NOT EXISTS sync_conflicts (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    entity_type     TEXT NOT NULL,
    entity_id       INTEGER,
    server_payload  TEXT NOT NULL,  -- server version of data
    local_payload   TEXT NOT NULL,  -- local version of data
    resolution      TEXT NOT NULL CHECK(resolution IN ('server_wins', 'local_wins', 'merged')),
    resolved_at     TEXT NOT NULL DEFAULT (datetime('now')),
    user_notified   INTEGER DEFAULT 0
);
```

---

## Sync Algorithm

```rust
/// Main sync orchestrator
struct SyncManager {
    client: SyncHttpClient,
    queue: PendingChangeQueue,
    resolver: ConflictResolver,
    state: SyncState,
}

impl SyncManager {
    /// Attempt a full sync cycle
    async fn sync(&mut self) -> SyncResult {
        // 1. Check connection
        if !self.is_online().await {
            return SyncResult::Offline;
        }

        // 2. Push local changes
        self.state = SyncState::Pushing;
        let push_result = self.push_local_changes().await?;

        // 3. Handle conflicts
        if !push_result.conflicts.is_empty() {
            self.state = SyncState::Resolving;
            self.resolve_conflicts(push_result.conflicts).await?;
        }

        // 4. Pull remote changes
        self.state = SyncState::Pulling;
        let pull_result = self.pull_remote_changes().await?;

        // 5. Apply remote changes
        self.state = SyncState::Applying;
        self.apply_remote_changes(pull_result.changes).await?;

        // 6. Update sync metadata
        self.state = SyncState::Idle;
        self.update_sync_metadata(pull_result.server_timestamp).await?;

        Ok(SyncResult::Success)
    }

    /// Push local pending changes to server
    async fn push_local_changes(&mut self) -> Result<PushResult> {
        let pending = self.queue.get_pending().await?;
        if pending.is_empty() {
            return Ok(PushResult::empty());
        }

        // Batch changes by type
        let batch = self.prepare_batch(pending);

        // Send to server
        let response = self.client.post_sync_push(batch).await?;

        // Mark synced changes as complete
        for accepted in &response.accepted {
            self.queue.mark_synced(&accepted.local_ref).await?;
        }

        Ok(PushResult {
            accepted: response.accepted,
            conflicts: response.conflicts,
            server_timestamp: response.server_timestamp,
        })
    }

    /// Pull remote changes from server
    async fn pull_remote_changes(&mut self) -> Result<PullResult> {
        let last_sync = self.get_last_sync_time().await?;

        let response = self.client.post_sync_pull(SyncPullRequest {
            device_id: self.device_id.clone(),
            last_sync_at: last_sync,
            entity_types: vec![
                "book", "bookmark", "progress", "setting"
            ],
        }).await?;

        Ok(PullResult {
            changes: response.changes,
            deleted: response.deleted,
            server_timestamp: response.server_timestamp,
        })
    }

    /// Apply remote changes to local database
    async fn apply_remote_changes(&mut self, changes: Vec<Change>) -> Result<()> {
        // Use a transaction for atomicity
        let tx = self.db.begin().await?;

        for change in changes {
            match change.action {
                Action::Create => {
                    // Check if entity already exists locally
                    if let Some(local) = self.find_local(&change).await? {
                        // Merge with local version
                        self.merge_entity(tx, local, change).await?;
                    } else {
                        // Insert new entity
                        self.insert_entity(tx, change).await?;
                    }
                },
                Action::Update => {
                    // Update local entity with server data
                    self.update_entity(tx, change).await?;
                },
                Action::Delete => {
                    // Soft delete or remove entity
                    self.remove_entity(tx, change).await?;
                },
            }
        }

        tx.commit().await?;
        Ok(())
    }
}
```

---

## Sync State Machine

```
                    ┌──────────┐
                    │  IDLE    │◄────────────────────┐
                    └────┬─────┘                      │
                         │                           │
                    ┌────▼─────┐                     │
                    │ CHECKING │                     │
                    │ CONNECTION│                     │
                    └────┬─────┘                     │
                         │                           │
              ┌──────────┼──────────┐                │
              │          │          │                │
         ┌────▼───┐ ┌───▼────┐ ┌───▼────┐          │
         │ OFFLINE│ │ONLINE  │ │  BUSY  │          │
         └────────┘ └───┬────┘ └────────┘          │
                        │                           │
                   ┌────▼─────┐                     │
                   │ PUSHING  │                     │
                   │ CHANGES  │                     │
                   └────┬─────┘                     │
                        │                           │
              ┌─────────┼──────────┐                │
              │         │          │                │
         ┌────▼───┐ ┌──▼───┐ ┌────▼────┐          │
         │CONFLICT│ │  NO  │ │ FAILED  │──────────►│
         │RESOLVE │ │CONFL │ └─────────┘           │
         └────┬───┘ └──┬───┘                       │
              │        │                           │
              └────────┼──────────┐                │
                       │          │                │
                  ┌────▼───┐ ┌────▼────┐           │
                  │PULLING │ │ SKIPPED │           │
                  │CHANGES │ └─────────┘           │
                  └────┬───┘                       │
                       │                           │
                  ┌────▼─────┐                     │
                  │ APPLYING │                     │
                  │ CHANGES  │                     │
                  └────┬─────┘                     │
                       │                           │
                  ┌────▼─────┐                     │
                  │ UPDATING │                     │
                  │ SYNC META│                     │
                  └────┬─────┘                     │
                       │                           │
                  ┌────▼─────┐                     │
                  │   DONE   │─────────────────────►│
                  └──────────┘                     │
                                                   │
                  Auto-trigger: timer every 5 min   │
                  Manual-trigger: on user action   │
                  Event-trigger: on data change    │
```

---

## Conflict Resolution

### Resolution Strategies

```rust
/// Resolve conflicts between local and server versions
struct ConflictResolver {
    strategies: HashMap<EntityType, ResolutionStrategy>,
}

enum ResolutionStrategy {
    /// Server version always wins (safe for low-conflict data)
    ServerWins,
    /// Local version wins (user is always right)
    LocalWins,
    /// Last write wins based on timestamp
    LastWriteWins,
    /// Merge changes (for set-like data)
    Merge,
    /// Highest value wins (for progress, counters)
    HighestWins,
}

impl ConflictResolver {
    fn new() -> Self {
        let mut strategies = HashMap::new();
        strategies.insert(EntityType::Book, ResolutionStrategy::LastWriteWins);
        strategies.insert(EntityType::Bookmark, ResolutionStrategy::LastWriteWins);
        strategies.insert(EntityType::Progress, ResolutionStrategy::HighestWins);
        strategies.insert(EntityType::Setting, ResolutionStrategy::LastWriteWins);
        // Deletes always win regardless of strategy
        Self { strategies }
    }

    fn resolve(&self, conflict: Conflict) -> ResolvedAction {
        // Delete always wins
        if conflict.local_action == Action::Delete ||
           conflict.server_action == Action::Delete {
            return ResolvedAction::Delete;
        }

        let strategy = self.strategies.get(&conflict.entity_type)
            .unwrap_or(&ResolutionStrategy::ServerWins);

        match strategy {
            ResolutionStrategy::HighestWins => {
                // For reading progress: highest page number wins
                let local_page = conflict.local_data["last_page"].as_i64().unwrap_or(0);
                let server_page = conflict.server_data["last_page"].as_i64().unwrap_or(0);
                if local_page >= server_page {
                    ResolvedAction::KeepLocal
                } else {
                    ResolvedAction::UseServer
                }
            },
            ResolutionStrategy::LastWriteWins => {
                if conflict.local_timestamp > conflict.server_timestamp {
                    ResolvedAction::KeepLocal
                } else {
                    ResolvedAction::UseServer
                }
            },
            ResolutionStrategy::LocalWins => {
                ResolvedAction::KeepLocal
            },
            ResolutionStrategy::ServerWins => {
                ResolvedAction::UseServer
            },
            ResolutionStrategy::Merge => {
                // Merge fields: union of favorites, latest of others
                ResolvedAction::Merge(merge_fields(conflict))
            },
        }
    }
}
```

### Conflict Notification
- Conflicts are logged to `sync_conflicts` table
- User is notified (non-blocking toast) when conflicts are auto-resolved
- Batch conflict summary available in Sync Status UI
- Manual override option in future UI

---

## Bidirectional Sync Flow

### Full Sync Cycle (Detailed)

```
DESKTOP                      SERVER                    SERVER DB
   │                           │                          │
   │  1. Check connection      │                          │
   │──────────────────────────►│                          │
   │◄──────────────────────────┤ OK                       │
   │                           │                          │
   │  2. POST /sync/push       │                          │
   │  { device_id, changes,    │                          │
   │    last_sync_at }         │                          │
   │──────────────────────────►│                          │
   │                           │  3. Validate changes     │
   │                           ├─────────────────────────►│
   │                           │◄─────────────────────────┤
   │                           │  4. Detect conflicts     │
   │                           │──────────────────────────┤
   │◄──────────────────────────┤ { accepted, conflicts,   │
   │                           │   server_changes }       │
   │                           │                          │
   │  5. Apply server response │                          │
   │  (mark synced, resolve    │                          │
   │   conflicts)              │                          │
   │                           │                          │
   │  6. POST /sync/pull       │                          │
   │  { device_id,             │                          │
   │    last_sync_at }         │                          │
   │──────────────────────────►│                          │
   │                           │  7. Query changes        │
   │                           ├─────────────────────────►│
   │                           │◄─────────────────────────┤
   │◄──────────────────────────┤ { changes, deleted,      │
   │                           │   server_timestamp }     │
   │                           │                          │
   │  8. Apply remote changes  │                          │
   │  9. Update sync metadata  │                          │
   │                           │                          │
```

---

## Delta-Based Synchronization

To minimize bandwidth, only **deltas** (changed fields) are transmitted, not entire entities.

```rust
/// Delta-based change representation
struct ChangeDelta {
    entity_type: EntityType,
    entity_uuid: String,
    /// Only changed fields included
    fields: HashMap<String, JsonValue>,
    /// Full version number for conflict detection
    version: u32,
    timestamp: i64,
}

/// Example: updating only last_page and is_completed of a progress entity
let delta = ChangeDelta {
    entity_type: EntityType::Progress,
    entity_uuid: "book-123-uuid",
    fields: {
        "last_page": 85,
        "is_completed": false,
    },
    version: 3,
    timestamp: now(),
};
```

### Benefits
- ✅ Reduces bandwidth (average 80% smaller payloads)
- ✅ Reduces conflict surface (only changed fields matter)
- ✅ Faster sync (less data to serialize/deserialize)
- ✅ Simpler merge logic (only changed fields need resolution)

---

## Performance Considerations

| Concern | Solution |
|---------|----------|
| **Large libraries (10,000+ comics)** | Paginated sync, batch size 100 items |
| **Big initial sync** | Full sync with progress tracking; resume capability |
| **High-frequency changes** | Debounce timer: batch changes within 5-second window |
| **Concurrent device sync** | Version-based optimistic locking |
| **Background sync battery** | Sync only on AC power or battery > 20% |
| **Data conflicts** | Auto-resolve with clear strategy; log for user review |

### Batch Sizes
```
Push: max 100 changes per request
Pull: max 500 entities per request
History sync: last 30 days only
Backup: entire dataset (async, notification on completion)
```

### Retry Strategy
```
First retry: 1 second
Second retry: 2 seconds
Third retry: 4 seconds
Fourth retry: 8 seconds
Subsequent: every 30 seconds
Max retries per change: 10 (then marked as failed)
```

---

*This document is a living blueprint. Last updated: July 2026.*
