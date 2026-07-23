# ☁️ Komik AI — Cloud Architecture

> **Version:** 1.0.0-rc1  
> **Status:** Blueprint / Design Phase  
> **Last Updated:** July 2026

---

## Table of Contents

1. [Architecture Overview](#architecture-overview)
2. [System Components](#system-components)
3. [Data Classification](#data-classification)
4. [Cloud Database Schema](#cloud-database-schema)
5. [Authentication Flow](#authentication-flow)
6. [Sync Flow](#sync-flow)
7. [Conflict Resolution](#conflict-resolution)
8. [Encryption Strategy](#encryption-strategy)
9. [Security Architecture](#security-architecture)
10. [Risks & Mitigations](#risks--mitigations)

---

## Architecture Overview

```
┌─────────────────────────────────────────────────────────────────────┐
│                        KOMIK AI ECOSYSTEM                          │
└─────────────────────────────────────────────────────────────────────┘
                                    │
         ┌──────────────────────────┼──────────────────────────┐
         │                          │                          │
    ┌────▼────┐              ┌─────▼─────┐             ┌──────▼──────┐
    │ Desktop │              │  Mobile   │             │   Web App   │
    │ (Tauri) │              │ (Android) │             │  (Future)   │
    └────┬────┘              └─────┬─────┘             └──────┬──────┘
         │                         │                          │
         └─────────────────────────┼──────────────────────────┘
                                   │
                          ┌────────▼────────┐
                          │   Cloud API     │
                          │  (REST + WSS)   │
                          └────────┬────────┘
                                   │
              ┌────────────────────┼────────────────────┐
              │                    │                    │
         ┌────▼────┐         ┌────▼────┐         ┌─────▼─────┐
         │  Auth   │         │  Sync   │         │  Storage  │
         │ Service │         │ Service │         │  Service  │
         └────┬────┘         └────┬────┘         └─────┬─────┘
              │                    │                    │
         ┌────▼────┐         ┌────▼────┐         ┌─────▼─────┐
         │  User   │         │  Sync   │         │  Object   │
         │   DB    │         │ Queue   │         │  Storage  │
         └─────────┘         └─────────┘         └───────────┘
```

### Component Description

| Component | Technology | Description |
|-----------|------------|-------------|
| **Desktop (Tauri)** | Rust + React | Primary client, runs sync in background thread |
| **Cloud API** | REST + WebSocket | Stateless API server for sync operations |
| **Auth Service** | JWT + OAuth2 | User authentication & device management |
| **Sync Service** | Push + Pull | Bidirectional data synchronization |
| **Storage Service** | S3-compatible | Comic file storage (binary blobs) |
| **User DB** | PostgreSQL | User accounts, devices, sync metadata |
| **Sync Queue** | Redis + PostgreSQL | Async job queue for sync operations |
| **Object Storage** | S3/MinIO | Comic files, cover images, backups |

---

## System Components

### 1. Desktop Client (Tauri)

**Sync Module** (new Rust module):
- `src-tauri/src/sync/` — New module for all sync logic
  - `mod.rs` — Module root, SyncManager
  - `client.rs` — HTTP client for API calls
  - `queue.rs` — Local sync queue (pending changes)
  - `conflict.rs` — Conflict detection & resolution
  - `crypto.rs` — Client-side encryption
  - `state.rs` — Sync state machine

**Sync State Machine:**
```
Idle → Dirty → Uploading → Processing → Downloading → Merging → Idle
              ↕                                      ↕
           Failed                                Conflict
```

### 2. Cloud API Server

**Technology Stack (recommended):**

| Layer | Technology | Justification |
|-------|------------|---------------|
| Runtime | Rust (Actix-Web / Axum) | Same language as desktop, shared types |
| Database | PostgreSQL | Relational, supports JSON, good replication |
| Cache | Redis | Sync queue, rate limiting, session cache |
| Storage | S3 / MinIO | Comic files, cover images, backups |
| Auth | JWT + OAuth2 | Industry standard, stateless |
| Real-time | WebSocket (via actix-ws) | Live sync notifications |

---

## Data Classification

### 1. Must Sync (Critical User Data)

| Data | Size | Conflict Risk | Sync Strategy |
|------|------|---------------|---------------|
| Bookmarks | Small (bytes) | High | CRDT + Last-Write-Wins |
| Reading History | Small | Medium | Last-Write-Wins (by page) |
| Settings | Small | Medium | Last-Write-Wins (per key) |
| Favorites | Small | Low | Set-based merge |
| Series Metadata | Small | Low | Last-Write-Wins |
| Comic Metadata (edits) | Small | Low | Last-Write-Wins |

**Reason:** These represent user intent and are manually created. Losing them would mean losing user progress and preferences.

### 2. Optional Sync (Regenerable Data)

| Data | Size | Conflict Risk | Sync Strategy |
|------|------|---------------|---------------|
| OCR Results | Medium | Low | Last-Write-Wins + lazy sync |
| Bubble Regions | Medium | Low | Last-Write-Wins + lazy sync |
| Translations | Medium | Low | Last-Write-Wins + lazy sync |
| Comic Files (CBZ) | Large (MB-GB) | None | Manual upload / skip |
| Cover Thumbnails | Small | None | Regenerate from source |

**Reason:** These can be regenerated by re-running the processing pipeline. Syncing them is a convenience, not a necessity.

### 3. Do Not Sync (Local Only)

| Data | Reason |
|------|--------|
| OCR Cache | Ephemeral, regenerated on demand |
| Translation Cache | Ephemeral, regenerated on demand |
| Image Processing Cache | Local performance optimization |
| Log Files | Device-specific debugging |
| Database Cache Indexes | Local performance optimization |
| Processing Queue State | Device-specific, ephemeral |

**Reason:** These are performance optimizations that can be rebuilt automatically.

---

## Cloud Database Schema

### Users
```sql
CREATE TABLE users (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    email           TEXT UNIQUE NOT NULL,
    username        TEXT UNIQUE NOT NULL,
    password_hash   TEXT NOT NULL,
    display_name    TEXT,
    avatar_url      TEXT,
    email_verified  BOOLEAN DEFAULT FALSE,
    created_at      TIMESTAMPTZ DEFAULT NOW(),
    updated_at      TIMESTAMPTZ DEFAULT NOW()
);
```

### Devices
```sql
CREATE TABLE devices (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id         UUID REFERENCES users(id) ON DELETE CASCADE,
    device_name     TEXT NOT NULL,
    device_type     TEXT CHECK(device_type IN ('desktop', 'mobile', 'web')),
    device_id_hash  TEXT UNIQUE NOT NULL, -- hashed device identifier
    public_key      TEXT, -- for end-to-end encryption
    last_sync_at    TIMESTAMPTZ,
    is_active       BOOLEAN DEFAULT TRUE,
    created_at      TIMESTAMPTZ DEFAULT NOW()
);
```

### Books (Comics)
```sql
CREATE TABLE books (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id         UUID REFERENCES users(id) ON DELETE CASCADE,
    local_comic_id  INTEGER NOT NULL, -- reference to local DB
    title           TEXT NOT NULL,
    series_title    TEXT,
    author          TEXT,
    genre           TEXT,
    volume          TEXT,
    chapter         TEXT,
    language        TEXT DEFAULT 'ja',
    file_format     TEXT,
    file_hash       TEXT,
    page_count      INTEGER DEFAULT 0,
    is_favorite     BOOLEAN DEFAULT FALSE,
    cover_url       TEXT,
    metadata_json   JSONB,
    is_deleted      BOOLEAN DEFAULT FALSE,
    version         INTEGER DEFAULT 1, -- for conflict detection
    created_at      TIMESTAMPTZ DEFAULT NOW(),
    updated_at      TIMESTAMPTZ DEFAULT NOW()
);
```

### Bookmarks
```sql
CREATE TABLE bookmarks (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id         UUID REFERENCES users(id) ON DELETE CASCADE,
    book_id         UUID REFERENCES books(id) ON DELETE CASCADE,
    page_number     INTEGER NOT NULL,
    label           TEXT,
    is_deleted      BOOLEAN DEFAULT FALSE,
    version         INTEGER DEFAULT 1,
    created_at      TIMESTAMPTZ DEFAULT NOW(),
    updated_at      TIMESTAMPTZ DEFAULT NOW(),
    UNIQUE(user_id, book_id, page_number)
);
```

### Reading Progress
```sql
CREATE TABLE reading_progress (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id         UUID REFERENCES users(id) ON DELETE CASCADE,
    book_id         UUID REFERENCES books(id) ON DELETE CASCADE,
    last_page       INTEGER DEFAULT 1,
    total_pages     INTEGER DEFAULT 0,
    progress_pct    REAL DEFAULT 0.0,
    is_completed    BOOLEAN DEFAULT FALSE,
    version         INTEGER DEFAULT 1,
    created_at      TIMESTAMPTZ DEFAULT NOW(),
    updated_at      TIMESTAMPTZ DEFAULT NOW(),
    UNIQUE(user_id, book_id)
);
```

### User Settings
```sql
CREATE TABLE user_settings (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id         UUID REFERENCES users(id) ON DELETE CASCADE,
    setting_key     TEXT NOT NULL,
    setting_value   TEXT NOT NULL,
    version         INTEGER DEFAULT 1,
    updated_at      TIMESTAMPTZ DEFAULT NOW(),
    UNIQUE(user_id, setting_key)
);
```

### Sync History
```sql
CREATE TABLE sync_history (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id         UUID REFERENCES users(id) ON DELETE CASCADE,
    device_id       UUID REFERENCES devices(id) ON DELETE SET NULL,
    sync_type       TEXT CHECK(sync_type IN ('push', 'pull', 'full')),
    status          TEXT CHECK(status IN ('started', 'in_progress', 'completed', 'failed')),
    items_synced    INTEGER DEFAULT 0,
    items_conflicted INTEGER DEFAULT 0,
    duration_ms     INTEGER,
    error_message   TEXT,
    started_at      TIMESTAMPTZ DEFAULT NOW(),
    completed_at    TIMESTAMPTZ
);
```

### Sync Queue
```sql
CREATE TABLE sync_queue (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id         UUID REFERENCES users(id) ON DELETE CASCADE,
    device_id       UUID REFERENCES devices(id) ON DELETE CASCADE,
    entity_type     TEXT NOT NULL, -- 'book', 'bookmark', 'progress', 'setting'
    entity_id       TEXT NOT NULL, -- local entity reference
    action          TEXT CHECK(action IN ('create', 'update', 'delete')),
    payload         JSONB, -- serialized entity data
    status          TEXT DEFAULT 'pending' CHECK(status IN ('pending', 'processing', 'completed', 'failed')),
    retry_count     INTEGER DEFAULT 0,
    created_at      TIMESTAMPTZ DEFAULT NOW(),
    processed_at    TIMESTAMPTZ
);
```

---

## Authentication Flow

```
┌──────────┐          ┌──────────┐          ┌──────────┐
│  Client  │          │   API    │          │   DB     │
└────┬─────┘          └────┬─────┘          └────┬─────┘
     │                     │                     │
     │  POST /auth/register│                     │
     │  {email, password}  │                     │
     ├────────────────────►│                     │
     │                     │   INSERT user       │
     │                     ├────────────────────►│
     │                     │◄────────────────────┤
     │  201 {user, token}  │                     │
     │◄────────────────────┤                     │
     │                     │                     │
     │  POST /auth/login   │                     │
     │  {email, password}  │                     │
     ├────────────────────►│                     │
     │                     │  SELECT user +      │
     │                     │  verify password    │
     │                     ├────────────────────►│
     │                     │◄────────────────────┤
     │  200 {access_token, │                     │
     │  refresh_token,     │                     │
     │  device_token}      │                     │
     │◄────────────────────┤                     │
     │                     │                     │
     │  POST /auth/refresh │                     │
     │  {refresh_token}    │                     │
     ├────────────────────►│                     │
     │  200 {access_token} │                     │
     │◄────────────────────┤                     │
     │                     │                     │
```

### Token Structure
```json
{
  "access_token": {
    "sub": "user_uuid",
    "device_id": "device_uuid",
    "exp": 3600,
    "iat": 1234567890,
    "type": "access"
  },
  "refresh_token": {
    "sub": "user_uuid",
    "exp": 2592000,
    "type": "refresh"
  }
}
```

### Device Registration
- Each device generates a unique device ID hash on first launch
- Device sends its public key during registration
- API returns a device-specific token for push notifications
- Device is tied to user account and can be revoked individually

---

## Sync Flow

### Push (Client → Server)
```
1. Client collects local changes since last sync
2. Groups changes by entity type
3. Sends batch to /sync/push endpoint
4. Server validates each change:
   a. Check entity version (optimistic locking)
   b. If version matches → apply change
   c. If version mismatch → return conflict
5. Server returns sync result with:
   - Accepted changes (with new versions)
   - Conflicts that need resolution
   - Server-side changes since client's last sync
6. Client applies server response locally
```

### Pull (Server → Client)
```
1. Client calls /sync/pull with last_sync_timestamp
2. Server returns all changes since timestamp
3. Client merges changes into local database
4. Client reports any conflicts back
```

### Incremental Sync Algorithm
```
sync_timestamp = get_last_sync_time()
local_changes = get_changes_since(sync_timestamp)

# Push phase
response = api.post("/sync/push", {
    device_id: device.id,
    last_sync: sync_timestamp,
    changes: local_changes
})

# Handle conflicts
for conflict in response.conflicts:
    resolve_conflict(conflict, strategy: AUTO_MERGE)

# Pull phase
remote_changes = api.post("/sync/pull", {
    device_id: device.id,
    last_sync: response.server_timestamp
})

# Apply remote changes
apply_remote_changes(remote_changes)

# Update sync state
set_last_sync_time(response.server_timestamp)
```

---

## Conflict Resolution

### Strategy Matrix

| Entity Type | Strategy | Rationale |
|-------------|----------|-----------|
| Bookmarks | Last-Write-Wins (by updated_at) | Manual action, latest intent matters |
| Reading Progress | Highest page wins | Reading further is forward progress |
| Settings | Last-Write-Wins (per key) | Each setting is independent |
| Favorites | Set merge (union) | Adding is non-destructive |
| Book Metadata | Last-Write-Wins | Edits are infrequent |
| Deleted Entities | Tombstone wins | Delete intent must be respected |

### CRDT-based Resolution
For high-conflict data (bookmarks, progress), use a simple CRDT-like approach:

```rust
enum SyncAction {
    Create { data: EntityData, timestamp: i64 },
    Update { data: EntityData, version: u32, timestamp: i64 },
    Delete { timestamp: i64 },
}

// Resolution rules:
// 1. Delete always wins (user intent)
// 2. Higher timestamp wins (latest action)
// 3. If same timestamp, higher device_id wins (deterministic)
// 4. Bookmarks with same page_number: merge labels
```

---

## Encryption Strategy

### In Transit
- **TLS 1.3** for all API communication
- **WSS** (WebSocket Secure) for real-time sync
- Certificate pinning on mobile clients

### At Rest (Server)
- Database encryption at rest (AWS RDS / PostgreSQL TDE)
- File storage encryption (S3 SSE-S3 or SSE-KMS)
- Backups encrypted with separate keys

### End-to-End (Optional, Future)
- Client-side encryption with user's private key
- Server stores encrypted blobs only
- Key management via user password (zero-knowledge)
- Library data encrypted per-device

```
                          ┌──────────────────┐
                          │  User Password   │
                          └────────┬─────────┘
                                   │
                                   ▼
                          ┌──────────────────┐
                          │   Key Derivation │
                          │  (Argon2id)      │
                          └────────┬─────────┘
                                   │
                    ┌──────────────┼──────────────┐
                    │              │              │
                    ▼              ▼              ▼
            ┌────────────┐ ┌────────────┐ ┌────────────┐
            │  Master    │ │  Auth Key  │ │  Storage   │
            │  Key (KEK) │ │ (Server)   │ │  Key (DEK) │
            └────────────┘ └────────────┘ └────────────┘
```

---

## Security Architecture

### Authentication
- Passwords hashed with **Argon2id** (memory-hard, GPU-resistant)
- JWT access tokens: 1 hour expiry
- Refresh tokens: 30 days, rotatable
- Device tokens: permanent until revoked

### Authorization
- All API endpoints require JWT in Authorization header
- Resource access verified against user_id in token
- Device-scoped tokens for push notifications

### Rate Limiting
- Auth endpoints: 5 requests/minute per IP
- Sync endpoints: 60 requests/minute per user
- File upload: 10 concurrent uploads per user

### Additional Security Measures
- **Email verification** required before sync activation
- **Device verification** — new devices require email confirmation
- **Session management** — view and revoke active sessions
- **Audit logging** — all sync operations logged
- **API keys** — optional for headless/automated access

---

## Risks & Mitigations

| Risk | Impact | Mitigation |
|------|--------|------------|
| **Large comic files** | Slow sync, bandwidth costs | Skip file sync v1; manual download; cloud storage only for metadata |
| **Offline conflicts** | Data loss | CRDT + Last-Write-Wins; clear user notification of conflicts |
| **Server downtime** | Sync unavailable | Offline-first design; queue changes locally; retry with exponential backoff |
| **Privacy concerns** | User data on cloud | Optional E2E encryption; clear privacy policy; data export/delete |
| **Cost scaling** | Infrastructure cost | Per-user storage limits; tiered pricing; compression |
| **Device theft** | Unauthorized access | Remote device revocation; biometric unlock; session management |

---

## Complexity Estimation

| Component | Complexity | Estimated Effort | Dependencies |
|-----------|------------|------------------|--------------|
| Cloud API Server | High | 4-6 weeks | PostgreSQL, Redis, S3 |
| Auth System | Medium | 2-3 weeks | — |
| Desktop Sync Client | High | 4-5 weeks | Rust + reqwest |
| Conflict Resolution | Medium | 2-3 weeks | — |
| Encryption | Medium | 2-3 weeks | — |
| Android Client | High | 4-6 weeks | Desktop API complete |
| Testing & QA | Medium | 2-3 weeks | All above |

**Total Estimated Effort: 20-28 weeks (5-7 months)**

---

*This document is a living blueprint. Last updated: July 2026.*
