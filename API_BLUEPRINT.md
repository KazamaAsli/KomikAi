# 🌐 Komik AI — API Blueprint

> **Version:** 1.0.0-rc1  
> **Status:** Blueprint / Design Phase  
> **Base URL:** `https://api.komik-ai.com/v1`

---

## Table of Contents

1. [Authentication](#authentication)
2. [Account Management](#account-management)
3. [Sync Operations](#sync-operations)
4. [Book Management](#book-management)
5. [Device Management](#device-management)
6. [Backup & Restore](#backup--restore)
7. [Error Handling](#error-handling)

---

## Authentication

### POST /auth/register
Create a new user account.

```
POST /auth/register
Content-Type: application/json

{
  "email": "user@example.com",
  "password": "securePassword123!",
  "username": "komikfan",
  "display_name": "Komik Fan"
}

Response 201:
{
  "user_id": "uuid",
  "email": "user@example.com",
  "username": "komikfan",
  "access_token": "jwt...",
  "refresh_token": "jwt...",
  "expires_in": 3600
}

Response 409: { "error": "email_exists" }
Response 422: { "error": "validation_error", "fields": { "email": "invalid format" } }
```

### POST /auth/login
Authenticate with email and password.

```
POST /auth/login
Content-Type: application/json

{
  "email": "user@example.com",
  "password": "securePassword123!",
  "device_id": "device-uuid",
  "device_name": "Windows Desktop",
  "device_type": "desktop"
}

Response 200:
{
  "user_id": "uuid",
  "access_token": "jwt...",
  "refresh_token": "jwt...",
  "device_token": "device-specific-jwt",
  "expires_in": 3600,
  "user": {
    "username": "komikfan",
    "display_name": "Komik Fan",
    "avatar_url": null
  }
}

Response 401: { "error": "invalid_credentials" }
```

### POST /auth/logout
Revoke current session.

```
POST /auth/logout
Authorization: Bearer <access_token>

{
  "device_id": "device-uuid",
  "revoke_all": false
}

Response 204: No Content
```

### POST /auth/refresh
Get a new access token using refresh token.

```
POST /auth/refresh
Content-Type: application/json

{
  "refresh_token": "jwt..."
}

Response 200:
{
  "access_token": "new-jwt...",
  "expires_in": 3600
}

Response 401: { "error": "invalid_refresh_token" }
```

### POST /auth/verify-email
Verify email address with code.

```
POST /auth/verify-email
Authorization: Bearer <access_token>

{
  "code": "123456"
}

Response 200: { "status": "verified" }
```

### POST /auth/resend-verification
Resend email verification code.

```
POST /auth/resend-verification
Authorization: Bearer <access_token>

Response 200: { "status": "sent", "cooldown_seconds": 60 }
```

---

## Account Management

### GET /account
Get current user account details.

```
GET /account
Authorization: Bearer <access_token>

Response 200:
{
  "user_id": "uuid",
  "email": "user@example.com",
  "username": "komikfan",
  "display_name": "Komik Fan",
  "avatar_url": null,
  "email_verified": true,
  "storage_used_bytes": 1048576,
  "storage_limit_bytes": 1073741824,
  "device_count": 2,
  "created_at": "2026-07-01T00:00:00Z"
}
```

### PATCH /account
Update account details.

```
PATCH /account
Authorization: Bearer <access_token>

{
  "display_name": "New Name",
  "username": "newname"
}

Response 200: { "updated": true }
```

### DELETE /account
Delete account and all associated data.

```
DELETE /account
Authorization: Bearer <access_token>

{
  "password": "current-password",
  "confirm": true
}

Response 200: { "status": "deleted", "scheduled_for": "2026-08-01T00:00:00Z" }

Note: Account is scheduled for deletion after 30-day grace period.
```

---

## Sync Operations

### POST /sync/push
Push local changes to the server.

```
POST /sync/push
Authorization: Bearer <access_token>

{
  "device_id": "device-uuid",
  "last_sync_at": "2026-07-25T12:00:00Z",
  "changes": [
    {
      "entity_type": "bookmark",
      "action": "create",
      "entity_id": "local-ref-1",
      "data": {
        "book_id": "book-uuid",
        "page_number": 42,
        "label": "Chapter reveal"
      },
      "timestamp": "2026-07-26T10:30:00Z"
    },
    {
      "entity_type": "progress",
      "action": "update",
      "entity_id": "local-ref-2",
      "data": {
        "book_id": "book-uuid",
        "last_page": 85,
        "is_completed": false
      },
      "version": 3,
      "timestamp": "2026-07-26T11:00:00Z"
    }
  ]
}

Response 200:
{
  "accepted": [
    {
      "entity_id": "server-uuid-1",
      "local_ref": "local-ref-1",
      "version": 1
    }
  ],
  "conflicts": [
    {
      "local_ref": "local-ref-2",
      "entity_type": "progress",
      "server_version": 4,
      "client_version": 3,
      "server_data": { "last_page": 90, "is_completed": true },
      "client_data": { "last_page": 85, "is_completed": false },
      "resolution": "server_wins"
    }
  ],
  "server_changes": [...],
  "server_timestamp": "2026-07-26T11:05:00Z"
}
```

### POST /sync/pull
Pull remote changes from the server.

```
POST /sync/pull
Authorization: Bearer <access_token>

{
  "device_id": "device-uuid",
  "last_sync_at": "2026-07-25T12:00:00Z",
  "entity_types": ["book", "bookmark", "progress", "setting"]
}

Response 200:
{
  "changes": [
    {
      "entity_type": "bookmark",
      "action": "create",
      "entity_id": "server-uuid",
      "data": { ... },
      "version": 2,
      "timestamp": "2026-07-26T09:00:00Z"
    }
  ],
  "deleted": [
    { "entity_type": "bookmark", "entity_id": "deleted-uuid", "timestamp": "2026-07-26T08:00:00Z" }
  ],
  "server_timestamp": "2026-07-26T11:05:00Z",
  "has_more": false
}
```

### POST /sync/full
Perform a full sync (initial setup or after data loss).

```
POST /sync/full
Authorization: Bearer <access_token>

{
  "device_id": "device-uuid",
  "last_known_data": {
    "books_updated_at": "2026-06-01T00:00:00Z",
    "bookmarks_updated_at": null,
    "progress_updated_at": null,
    "settings_updated_at": null
  }
}

Response 200: Full snapshot of all data since last_known timestamps.
Note: For initial sync, set all to null to receive complete snapshot.
```

### GET /sync/status
Get current sync status and pending changes count.

```
GET /sync/status
Authorization: Bearer <access_token>

Response 200:
{
  "last_sync_at": "2026-07-26T11:05:00Z",
  "pending_push_count": 0,
  "pending_pull_count": 3,
  "device_sync_status": [
    {
      "device_id": "uuid",
      "device_name": "Windows Desktop",
      "last_sync_at": "2026-07-26T11:05:00Z"
    }
  ]
}
```

---

## Book Management

### GET /books
List all synced books for the user.

```
GET /books
Authorization: Bearer <access_token>

Query Parameters:
  ?page=1&per_page=20&sort=updated_at&order=desc
  &favorites=true
  &search=one+piece

Response 200:
{
  "items": [
    {
      "id": "book-uuid",
      "local_comic_id": 42,
      "title": "One Piece v1",
      "author": "Oda",
      "page_count": 200,
      "is_favorite": true,
      "cover_url": "https://storage.komik-ai.com/covers/...",
      "updated_at": "2026-07-26T10:00:00Z"
    }
  ],
  "total": 150,
  "page": 1,
  "per_page": 20
}
```

### GET /books/:id
Get detailed book information.

```
GET /books/:id
Authorization: Bearer <access_token>

Response 200:
{
  "id": "book-uuid",
  "local_comic_id": 42,
  "title": "One Piece v1",
  "series_title": "One Piece",
  "author": "Eiichiro Oda",
  "genre": "Shonen, Adventure",
  "volume": "1",
  "chapter": null,
  "language": "ja",
  "file_format": "cbz",
  "page_count": 200,
  "is_favorite": false,
  "cover_url": "https://...",
  "metadata": { ... },
  "bookmarks": [
    { "id": "uuid", "page_number": 42, "label": "Chapter 1 start" }
  ],
  "progress": {
    "last_page": 85,
    "progress_pct": 42.5,
    "is_completed": false
  },
  "version": 3,
  "created_at": "2026-07-01T00:00:00Z",
  "updated_at": "2026-07-26T10:00:00Z"
}
```

### POST /books
Register a new book for sync.

```
POST /books
Authorization: Bearer <access_token>

{
  "local_comic_id": 42,
  "title": "One Piece v1",
  "series_title": "One Piece",
  "author": "Eiichiro Oda",
  "genre": "Shonen Adventure",
  "volume": "1",
  "file_format": "cbz",
  "page_count": 200,
  "file_hash": "blake3-hash",
  "metadata": { ... }
}

Response 201:
{
  "id": "book-uuid",
  "version": 1
}
```

### PATCH /books/:id
Update book metadata.

```
PATCH /books/:id
Authorization: Bearer <access_token>

{
  "is_favorite": true,
  "title": "Updated Title",
  "version": 3
}

Response 200:
{
  "id": "book-uuid",
  "version": 4,
  "conflict": false
}

Response 409:
{
  "error": "version_conflict",
  "current_version": 4,
  "your_version": 3,
  "server_data": { ... }
}
```

### GET /books/:id/sync
Get sync state for a specific book.

```
GET /books/:id/sync
Authorization: Bearer <access_token>

Response 200:
{
  "bookmarks_synced": true,
  "progress_synced": true,
  "metadata_synced": false,
  "ocr_data_synced": false,
  "translation_data_synced": false,
  "last_synced_at": "2026-07-26T10:00:00Z"
}
```

---

## Device Management

### GET /devices
List all registered devices.

```
GET /devices
Authorization: Bearer <access_token>

Response 200:
{
  "devices": [
    {
      "id": "uuid",
      "device_name": "Windows Desktop",
      "device_type": "desktop",
      "is_active": true,
      "last_sync_at": "2026-07-26T11:00:00Z",
      "created_at": "2026-07-01T00:00:00Z"
    },
    {
      "id": "uuid",
      "device_name": "Pixel 9",
      "device_type": "mobile",
      "is_active": true,
      "last_sync_at": "2026-07-25T15:00:00Z",
      "created_at": "2026-07-15T00:00:00Z"
    }
  ]
}
```

### DELETE /devices/:id
Revoke device access.

```
DELETE /devices/:id
Authorization: Bearer <access_token>

Response 204: No Content
Note: Device will need to re-authenticate on next sync.
```

---

## Backup & Restore

### POST /backup
Create a full backup of user data.

```
POST /backup
Authorization: Bearer <access_token>

Response 202:
{
  "backup_id": "uuid",
  "status": "processing",
  "estimated_size_bytes": 52428800,
  "created_at": "2026-07-26T12:00:00Z"
}
```

### GET /backup/:id/status
Check backup status.

```
GET /backup/:id/status
Authorization: Bearer <access_token>

Response 200:
{
  "backup_id": "uuid",
  "status": "completed",  // "processing" | "completed" | "failed"
  "size_bytes": 52428800,
  "download_url": "https://storage.komik-ai.com/backups/...",
  "download_url_expires_at": "2026-07-27T12:00:00Z",
  "completed_at": "2026-07-26T12:05:00Z"
}
```

### POST /restore
Restore from a backup.

```
POST /restore
Authorization: Bearer <access_token>

{
  "backup_id": "uuid",
  "replace_existing": true
}

Response 202:
{
  "restore_id": "uuid",
  "status": "processing",
  "estimated_duration_seconds": 120
}
```

### GET /restore/:id/status
Check restore status.

```
GET /restore/:id/status
Authorization: Bearer <access_token>

Response 200:
{
  "restore_id": "uuid",
  "status": "completed",
  "items_restored": {
    "books": 150,
    "bookmarks": 320,
    "progress": 150,
    "settings": 12
  }
}
```

---

## Error Handling

### Standard Error Response Format
```json
{
  "error": {
    "code": "validation_error",
    "message": "Human-readable error description",
    "details": {
      "field": "email",
      "reason": "Invalid email format"
    },
    "request_id": "trace-id-for-debugging"
  }
}
```

### Error Codes

| HTTP Status | Error Code | Description |
|-------------|------------|-------------|
| 400 | `invalid_request` | Malformed request body |
| 401 | `unauthorized` | Missing or invalid access token |
| 401 | `token_expired` | Access token expired, use refresh |
| 403 | `forbidden` | Insufficient permissions |
| 404 | `not_found` | Resource not found |
| 409 | `version_conflict` | Entity version mismatch (sync conflict) |
| 409 | `email_exists` | Email already registered |
| 422 | `validation_error` | Request validation failed |
| 429 | `rate_limited` | Too many requests |
| 500 | `internal_error` | Server error |
| 503 | `service_unavailable` | Maintenance or overload |

### Rate Limiting Headers
```
X-RateLimit-Limit: 60
X-RateLimit-Remaining: 42
X-RateLimit-Reset: 1627344000
Retry-After: 30
```

---

*This document is a living blueprint. Last updated: July 2026.*
