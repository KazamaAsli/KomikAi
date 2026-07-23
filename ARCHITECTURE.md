# Architecture

## Overview

AI Comic Reader is a desktop application built with Tauri v2, using a Rust backend for performance-critical operations (OCR, image processing, translation) and a React/TypeScript frontend for the user interface.

## Architecture Diagram

```
┌──────────────────────────────────────────────────────────────────┐
│                    Frontend (React + TypeScript)                   │
│  ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌────────────────────┐  │
│  │ Library  │ │  Reader  │ │  Batch   │ │  Import Dialog     │  │
│  │ Browser  │ │   View   │ │ Manager  │ │                    │  │
│  └────┬─────┘ └────┬─────┘ └────┬─────┘ └─────────┬──────────┘  │
│       │            │            │                  │             │
│  ┌────▼────────────▼────────────▼──────────────────▼──────────┐  │
│  │               Zustand Stores (State Management)             │  │
│  └───────────────────────────┬─────────────────────────────────┘  │
│                              │ Tauri invoke (IPC)                 │
└──────────────────────────────┼───────────────────────────────────┘
                               │
┌──────────────────────────────┼───────────────────────────────────┐
│                    Tauri Backend (Rust)                          │
│  ┌───────────────────────────▼─────────────────────────────────┐ │
│  │                    Command Handlers                          │ │
│  │   Library │ Reader │ OCR │ Translation │ Batch │ Settings   │ │
│  └───────────┬─────────┬──────┬─────────────┬───────┬──────────┘ │
│              │         │      │             │       │            │
│  ┌───────────▼─────────▼──────▼─────────────▼───────▼──────────┐ │
│  │                     Service Layer                            │ │
│  │  LibraryService │ ReaderService │ OcrService │ Translation   │ │
│  │  BubbleService │ HistoryService │ SearchService │ Settings   │ │
│  └───────────┬─────────┬──────────────┬────────────────────────┘ │
│              │         │              │                          │
│  ┌───────────▼─────────▼──────────────▼────────────────────────┐ │
│  │                   Engine Layer                               │ │
│  │  OCR Engine │ Bubble Detection │ Translation Pipeline       │ │
│  │  Image Processing │ Overlay Renderer │ Batch Worker         │ │
│  └───────────┬─────────┬──────────────┬────────────────────────┘ │
│              │         │              │                          │
│  ┌───────────▼─────────▼──────────────▼────────────────────────┐ │
│  │                   Infrastructure Layer                        │ │
│  │  SQLite DB │ File Service │ Archive Reader │ Caching         │ │
│  └─────────────────────────────────────────────────────────────┘ │
└──────────────────────────────────────────────────────────────────┘
```

## Key Design Decisions

### 1. Trait-Based Services
Each service is defined as a trait (e.g., `OcrService`, `TranslationService`) with a concrete implementation. This enables:
- Easy testing via mock implementations
- Future backend swapping (e.g., replace OpenAI with local LLM)
- Clean separation of interface and implementation

### 2. SQLite with WAL Mode
- Single-file database with Write-Ahead Logging for concurrent reads
- FTS5 full-text search for comic library
- Migration system using sequential SQL files
- All service layers own their queries

### 3. Asynchronous Processing
- Tokio runtime for all async operations
- Background worker for batch job processing
- Queue-based job management with persistence
- Cancel flags for long-running operations

### 4. Caching Strategy
- **LRU Caches**: In-memory LRU caches for OCR results, translations, bubble data, overlay layouts, and image processing results
- **Disk Cache**: Extracted page images, thumbnails, processed images
- **Database Cache**: Translation cache table for persistent caching

## Module Responsibilities

### Frontend Modules
| Module | Responsibility |
|--------|---------------|
| `stores/` | Zustand state stores for library, reader, overlay, batch, settings, bookmarks, history |
| `components/Library/` | Comic grid, detail panel, context menu, search |
| `components/Reader/` | Page viewer, translation overlay, zoom, navigation |
| `components/BatchManager/` | Job queue UI, progress tracking, controls |
| `components/Import/` | Import dialog for folders and CBZ files |

### Backend Modules
| Module | Responsibility |
|--------|---------------|
| `commands/` | Tauri command handlers (IPC bridge) |
| `services/` | Business logic layer |
| `batch_processing/` | Job queue management, background worker, persistence |
| `ocr/` | OCR engine with pluggable backends |
| `bubble_detection/` | Speech bubble detection and OCR matching |
| `translation/` | AI translation pipeline, caching, queue |
| `image_processing/` | Image inpainting, blending, mask generation |
| `overlay/` | Translation overlay layout and rendering |

## Data Flow

### Import Flow
```
File → ArchiveReader → ImportEngine → Pages DB → Thumbnail Generation
```

### Reading Flow  
```
Reader (open comic) → Page Image Load → OCR Check → 
Bubble Detection → Translation → Overlay Render → Display
```

### Batch Processing Flow
```
User creates job → QueueManager adds job → Persistence stores job →
BackgroundWorker picks job → Dispatches to service → 
Service processes pages → Results stored in DB → Job marked complete
```
