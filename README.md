<div align="center">
  <br/>
  <img src="assets/branding/logo-master.svg" alt="Komik AI Logo" width="180" height="180"/>
  <br/>
  <h1>Komik AI</h1>
  <p><b>Read Smarter with AI</b></p>
  <p>
    <b>v1.0.0</b> •
    <a href="#features">Features</a> •
    <a href="#installation">Installation</a> •
    <a href="#configuration">Configuration</a> •
    <a href="#tech-stack">Tech Stack</a> •
    <a href="BRANDING.md">Brand Kit</a>
  </p>
  <p>
    <img src="https://img.shields.io/badge/version-1.0.0-blue?style=flat-square&color=2563EB" alt="Version"/>
    <img src="https://img.shields.io/badge/license-MIT-green?style=flat-square&color=22C55E" alt="License"/>
    <img src="https://img.shields.io/badge/tauri-v2-purple?style=flat-square&color=06B6D4" alt="Tauri"/>
    <img src="https://img.shields.io/badge/react-19-cyan?style=flat-square&color=3B82F6" alt="React"/>
  </p>
  <br/>
</div>

AI-powered desktop application for reading, translating, and processing comic books. Built with [Tauri v2](https://v2.tauri.app) and [React](https://react.dev).

## Features

- **📚 Comic Library Management** — Import, organize, and browse your comic collection (CBZ, folder support)
- **🔍 OCR Engine** — Detect and extract text from comic pages
- **💬 Bubble Detection** — Automatically identify speech bubbles, thought bubbles, captions, and narration
- **🌐 AI Translation** — Translate comic text using AI providers (OpenAI-compatible API)
- **🎨 Image Processing** — Clean bubble areas, inpaint backgrounds, and overlay translations
- **📖 Advanced Reader** — Double-page spread, zoom, goto, bookmarks, reading history
- **⚡ Batch Processing** — Queue and automate OCR, bubble detection, and translation jobs
- **🔎 Full-Text Search** — Search your library by title, author, or genre
- **💾 Persistent Cache** — Thumbnail, OCR, translation, and image processing caches

## Installation

### Prerequisites

- [Node.js](https://nodejs.org/) v18+
- [Rust](https://www.rust-lang.org/) (latest stable)
- [System dependencies for Tauri v2](https://v2.tauri.app/start/prerequisites/)

### Development

```bash
# Clone the repository
git clone <repository-url>
cd komik-ai

# Install JavaScript dependencies
npm install

# Run in development mode
npm run tauri dev
```

### Production Build

```bash
npm run tauri build
```

The bundled application will be available in `src-tauri/target/release/bundle/`.

## Project Structure

```
src/                          # React frontend
├── components/               # UI components
│   ├── BatchManager/         # Batch job management UI
│   ├── Common/               # Shared components (ErrorBoundary, SplashScreen, AboutDialog)
│   ├── Import/               # Import dialog
│   ├── Layout/               # App layout (Sidebar)
│   ├── Library/              # Library browser, detail panel, context menu
│   └── Reader/               # Comic reader with overlay support
├── hooks/                    # Custom React hooks
├── stores/                   # Zustand state stores
├── styles/                   # CSS variables and styles
└── types/                    # TypeScript type definitions

src-tauri/                    # Rust backend
├── src/
│   ├── batch_processing/     # Job queue, worker, persistence, logging
│   ├── bubble_detection/     # Speech bubble detection engine
│   ├── commands/             # Tauri command handlers
│   ├── config.rs             # Application configuration
│   ├── db/                   # Database migrations (SQLite)
│   ├── error.rs              # Error types
│   ├── image_processing/     # Image inpainting and processing pipeline
│   ├── infrastructure/       # File service, archive reader, thumbnails
│   ├── logging.rs            # Logging setup
│   ├── models/               # Data models
│   ├── ocr/                  # OCR engine (backend, preprocessing)
│   ├── overlay/              # Translation overlay rendering
│   ├── services/             # Business logic services
│   ├── state.rs              # Application state
│   └── translation/          # AI translation engine
├── tauri.conf.json           # Tauri configuration
└── Cargo.toml                # Rust dependencies
```

## Configuration

The application stores configuration in the platform-specific data directory:
- **Windows**: `%APPDATA%/com.komik-ai/KomikAI/`
- **macOS**: `~/Library/Application Support/com.komik-ai/KomikAI/`
- **Linux**: `~/.local/share/com.komik-ai/KomikAI/`

Key environment variables:
- `KOMIK_AI_API_KEY` — OpenAI API key for translation
- `KOMIK_AI_API_URL` — Custom API endpoint URL
- `KOMIK_AI_MODEL` — Model name (default: `gpt-4o-mini`)
- `KOMIK_AI_LOG_LEVEL` — Log level (default: `info`)

## API Key Setup (Translation)

1. Obtain an API key from [OpenAI](https://platform.openai.com/api-keys) or a compatible provider.
2. Set the environment variable `KOMIK_AI_API_KEY` or configure it via the app settings.
3. (Optional) Set `KOMIK_AI_API_URL` for custom endpoints or `KOMIK_AI_MODEL` for a different model.

## Tech Stack

| Layer | Technology |
|-------|-----------|
| Frontend | React 19, TypeScript, Zustand |
| Desktop Shell | Tauri v2 |
| Backend | Rust, Tokio (async) |
| Database | SQLite via sqlx |
| OCR | Pluggable backend (mock, Tesseract-ready) |
| Image Processing | Rust `image` crate, custom inpainting |
| Translation | OpenAI-compatible API |
| Logging | tracing + tracing-subscriber |

## Documentation

- [Brand Kit](./BRANDING.md) — Brand identity, logo usage, color palette, typography
- [ARCHITECTURE.md](./ARCHITECTURE.md) — System architecture and design decisions
- [CHANGELOG.md](./CHANGELOG.md) — Version history
- [ROADMAP.md](./ROADMAP.md) — Planned features and milestones
- [KNOWN_ISSUES.md](./KNOWN_ISSUES.md) — Known limitations and issues
- [CONTRIBUTING.md](./CONTRIBUTING.md) — Contribution guidelines

## License

MIT — © 2026 Komik AI
