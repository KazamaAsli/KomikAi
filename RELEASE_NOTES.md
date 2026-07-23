# 🚀 Komik AI v1.0.0 — Stable Release

> **Read Smarter with AI**  
> Release Date: July 26, 2026

---

## Overview

Komik AI is an AI-powered desktop comic reader that breaks language barriers. This stable release marks the first production-ready version of the application, ready for public distribution.

---

## What's New

### 📖 Intelligent Comic Reader
- Double-page spread mode with smooth zoom
- Bookmark any page with `Ctrl+B`
- Reading history with progress tracking
- Goto page, fit-to-width, fit-to-height, and actual-size zoom modes

### 🤖 AI-Powered Features
- **Bubble Detection** — Automatically identifies speech bubbles, thought bubbles, captions, and narration
- **OCR Engine** — Detects and extracts text from comic pages
- **AI Translation** — Translates comic text using OpenAI-compatible providers
- **Batch Processing** — Queue and automate OCR, bubble detection, and translation for entire libraries

### 📚 Library Management
- Import from CBZ archives or folder structures
- Full-text search across title, author, and genre
- Filter and sort by format, language, favorites
- Comic detail panel with metadata and quick actions

### 🎨 Modern UI/UX
- Clean, minimal interface inspired by Notion and VS Code
- Dark theme with light theme support
- Smooth animations and micro-interactions
- Responsive layout with sidebar navigation

---

## System Requirements

| Platform | Minimum Requirements |
|----------|---------------------|
| **Windows** | Windows 10+, 64-bit, 4GB RAM |
| **macOS** | macOS 11 (Big Sur)+, 4GB RAM |
| **Linux** | Recent distribution, 4GB RAM |

---

## Installation

### Windows
1. Download the `.msi` or `.exe` installer from the releases page
2. Run the installer and follow the setup wizard
3. Launch Komik AI from the desktop shortcut or Start Menu

### macOS
1. Download the `.dmg` file from the releases page
2. Drag Komik AI to the Applications folder
3. Launch from Applications or Launchpad

### Linux
1. Download the `.deb` or `.AppImage` from the releases page
2. Install using your package manager or run the AppImage directly

---

## Configuration

### API Key Setup (For Translation)
Komik AI requires an API key from an OpenAI-compatible provider for translation features:

```bash
# Environment variable (recommended)
export KOMIK_AI_API_KEY="your-api-key-here"

# Optional: Custom API endpoint
export KOMIK_AI_API_URL="https://api.openai.com/v1"

# Optional: Custom model
export KOMIK_AI_MODEL="gpt-4o-mini"
```

Alternatively, configure these via the Settings panel in the application.

---

## Known Issues

See [KNOWN_ISSUES.md](./KNOWN_ISSUES.md) for a complete list.

### High Priority
- OCR auto-rotation detection not implemented (uses manual rotation only)
- Default translation provider is a mock — real API key required for actual translations
- CPU-based inpainting only (no GPU acceleration)

### Medium Priority
- Maximum 1 concurrent database connection (SQLite limitation)
- Large libraries (10,000+ comics) may experience increased memory usage
- Ineffective dynamic import warning for Tauri API module (no functional impact)

---

## Changelog

See [CHANGELOG.md](./CHANGELOG.md) for the complete version history.

---

## Documentation

- [Brand Kit](./BRANDING.md) — Brand identity, logo usage, color palette
- [Design System](./DESIGN_SYSTEM.md) — Design tokens, components, accessibility
- [Architecture](./ARCHITECTURE.md) — System architecture and design decisions
- [Installation Guide](./INSTALLATION.md) — Detailed installation instructions

---

## Feedback & Support

- **GitHub Issues:** Report bugs and request features via the issue tracker
- **Contributions:** See [CONTRIBUTING.md](./CONTRIBUTING.md) for guidelines

---

## License

MIT — © 2026 Komik AI. All rights reserved.
