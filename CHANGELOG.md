# Changelog

All notable changes to this project will be documented in this file.

## [1.0.0] — 2026-07-26 — Stable Release

### Added
- MIT LICENSE file created
- `is_empty()` methods on BubbleCache and TranslationCache

### Fixed
- Clippy `empty_line_after_doc_comments` warning in file_service.rs
- Clippy `contains_key` suggestion in bubble_detection/cache.rs
- Clippy `manual_clamp` warnings in ocr/preprocess.rs (2 instances)
- Clippy `missing_is_empty` warnings for cache types

### Quality
- All versions synced to `1.0.0` across package.json, Cargo.toml, tauri.conf.json
- Pre-release version `1.0.0-rc1` is superseded by `1.0.0` Stable
- npm audit: 0 vulnerabilities
- cargo check: passes
- cargo clippy: 5 pre-existing warnings remaining (from_str naming, too_many_arguments — non-blocking)
- cargo fmt: passes
- npm run build: passes
- npm run tauri build: verified up to Rust compilation step

## [1.0.0-rc1] — 2026-07-26 — Release Candidate

### Added
- Brand Kit resmi: logo-master.svg, favicon, icon.ico, Android Adaptive Icon
- Semua varian logo: light, dark, monochrome, horizontal, vertical
- Splash Screen dengan full Komik AI branding
- About Dialog dengan info versi, build, license
- GitHub banner & social preview assets
- BRANDING.md — Brand Story, Vision, Mission, Core Values, Tone of Voice
- DESIGN_SYSTEM.md — Design tokens, component styles, accessibility guidelines
- PWA manifest.json dengan brand icons & theme colors
- OG meta tags, Twitter Cards, apple-touch-icon
- Skeleton loading components (.skeleton, .skeleton-text, .skeleton-cover)
- Custom toggle/switch component (.toggle)
- CSS tooltip support ([data-tooltip])
- Elevation system (elevation-0 through elevation-5)
- Animated progress bar (optional .active modifier for shimmer)
- Transition tokens: spring, smooth easing

### Changed
- **UI/UX Overhaul:** Complete visual refresh with 3D card hover, micro-interactions, smoother animations
- **Sidebar:** Official Komik AI logo with robot mascot
- **Buttons:** Enhanced hover states (glow, translateY, elevation)
- **Cards:** 3D perspective hover with translateY(-6px) scale(1.02)
- **Empty States:** Hover animation on icons
- **History/Bookmarks:** translateX hover effect with elevation
- **Progress Bars:** Animated gradient (when .active class added)
- **Dialogs:** Unified overlay styles with backdrop-filter blur
- **Scrollbar:** Smoother transitions
- **Inputs:** Background change on focus for better contrast
- **Filter Buttons:** translateY(-1px) on hover with glow on active
- **Selection Toolbar:** slideUp animation
- **Batch Summary Cards:** translateY(-2px) on hover
- **Onboarding Tips:** translateY(-2px) on hover
- **Reader Buttons:** Enhanced active state with scale(0.95)
- **Tauri Config:** Added publisher, copyright, short & long descriptions
- **Rust Startup:** Message updated to use brand slogan
- **ARCHITECTURE.md:** Brand name consistency fix

### Fixed
- All placeholder branding references replaced with official assets
- Duplicate @keyframes shimmer removed
- Button overflow hidden removed (no ripple JS required)
- detail-panel-close rotate(90deg) removed (unexpected UX)
- --color-volume moved to proper variables.css location
- --blur-xl removed (unused token)
- 12 clippy warnings remaining (pre-existing, non-blocking)

## [0.2.0] — 2026-07-23 — Release Candidate

### Added
- Batch processing queue with persistent job storage
- Background worker with service dispatching for OCR, bubble detection, and translation
- Image processing pipeline (mask generation, inpainting, blending)
- Translation overlay rendering with configurable styles
- Full-text search across comic library
- Bookmark and reading history tracking

### Changed
- Upgraded to Tauri v2
- Migrated state management to Zustand
- Refactored services to use trait-based architecture
- Improved error handling with unified `AppError` type
- Enhanced logging with structured JSON output

### Fixed
- Timestamp consistency across all modules (epoch seconds format)
- Removed dead code warnings (unused constants, functions, fields)
- Hardware-accelerated: none

### Performance
- Database: WAL mode, tuned cache size, busy timeout
- LRU caches for OCR, translation, bubble detection, and image processing
- Paginated queries for library browsing

## [0.1.0] — 2026-06-01 — Initial Development

### Added
- Project scaffolding with Tauri v2 + React + TypeScript
- Database schema: series, comics, pages, OCR regions, translations, bookmarks, reading history
- Comic library browser with grid view and search
- Basic comic reader with page navigation
- CBZ archive extraction
- Import engine for folders and CBZ files
- Mock OCR backend for development
- Mock translation provider for development
- Settings management
