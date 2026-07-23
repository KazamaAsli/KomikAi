# 🗺️ Komik AI — Android Implementation Roadmap

> **Version:** 1.0.0-rc1  
> **Status:** Planning Phase  
> **Platform:** Android 8.0+  
> **Target SDK:** Android 15 (API 35)

---

## Overview

Roadmap implementasi aplikasi Android Komik AI Reader. Dibagi menjadi 5 milestone dengan dependensi, deliverable, dan estimasi yang jelas.

**Estimasi Total:** 24-32 minggu (6-8 bulan)

**Tim yang Dibutuhkan:** 
- 1 Android Engineer (full-time)
- 0.5 UI/UX Designer (first 8 weeks)
- 0.5 QA Engineer (from milestone 3)

---

## Milestone 1 — Foundation (Weeks 1-4)

**Goal:** Project scaffolding, architecture setup, dan navigasi dasar.

### Deliverables
```
com.komikai/
├── app/
│   ├── KomikAiApplication.kt        ✅
│   ├── MainActivity.kt              ✅
│   └── di/                          ✅  Dependency Injection setup
│
├── presentation/
│   ├── navigation/
│   │   ├── NavGraph.kt              ✅
│   │   └── Screen.kt                ✅
│   ├── theme/
│   │   ├── Theme.kt                 ✅  Material You + brand colors
│   │   ├── Color.kt                 ✅
│   │   ├── Type.kt                  ✅  Inter font
│   │   └── Shape.kt                 ✅  Brand radius tokens
│   ├── splash/
│   │   └── SplashScreen.kt          ✅
│   └── components/
│       ├── ComicCard.kt             ✅  Placeholder design
│       ├── EmptyState.kt            ✅
│       ├── LoadingIndicator.kt      ✅
│       └── ErrorView.kt             ✅
│
├── domain/
│   └── model/
│       ├── Comic.kt                 ✅
│       ├── Bookmark.kt              ✅
│       └── ReadingProgress.kt       ✅
│
├── data/
│   ├── local/
│   │   └── db/
│   │       ├── KomikAiDatabase.kt   ✅  Room DB setup
│   │       └── dao/                 ✅  Basic DAOs
│   └── repository/
│       └── ComicRepositoryImpl.kt   ✅
│
└── infrastructure/
    ├── file/
    │   └── ComicFileManager.kt      ✅  CBZ extraction
    └── image/
        └── ImageLoader.kt           ✅  Coil configuration
```

### Key Decisions
- **Min SDK:** API 26 (Android 8.0) — 95%+ market coverage
- **Target SDK:** API 35 (Android 15)
- **Navigation:** Compose Navigation with type-safe routes
- **Database:** Room with pre-populated schema from desktop
- **DI:** Hilt (Google standard)

### Dependencies
- Kotlin 2.0+ knowledge
- Jetpack Compose familiarity

### Complexity: ⭐⭐☆☆☆ (Low-Medium)

---

## Milestone 2 — Core Features (Weeks 4-10)

**Goal:** Library, reader, dan navigasi dasar berfungsi penuh.

### Deliverables

#### 2A — Library Screen (Weeks 4-5)
- [ ] Comic grid with `LazyVerticalGrid` (2 columns)
- [ ] Pull-to-refresh
- [ ] Filter chips (All, Favorites, Series)
- [ ] Skeleton loading shimmer
- [ ] Long-press context menu
- [ ] Favorites toggle

#### 2B — CBZ Import (Weeks 5-6)
- [ ] SAF (Storage Access Framework) file picker
- [ ] CBZ extraction to app storage
- [ ] Page parsing and indexing
- [ ] Cover thumbnail generation
- [ ] Import progress dialog

#### 2C — Comic Reader (Weeks 6-9)
- [ ] Page rendering with SubsamplingScaleImageView
- [ ] Single page mode
- [ ] Pinch-to-zoom + double-tap zoom
- [ ] Tap zones for prev/next page
- [ ] Page slider (bottom bar)
- [ ] Top bar (back, title, menu)
- [ ] Auto-hide bars
- [ ] Reading progress tracking

#### 2D — Search & History (Weeks 9-10)
- [ ] Search screen with debounced text input
- [ ] FTS5 full-text search (Room)
- [ ] Continue Reading screen
- [ ] Reading history (grouped)

### Complexity: ⭐⭐⭐⭐☆ (High)

---

## Milestone 3 — Bookmarks & Polish (Weeks 10-14)

**Goal:** Bookmarks, settings, theming, dan UI polish.

### Deliverables

#### 3A — Bookmarks (Weeks 10-11)
- [ ] Add bookmark from reader (bottom sheet dialog)
- [ ] Label bookmarks
- [ ] Bookmarks list screen
- [ ] Navigate to bookmark page
- [ ] Remove bookmark

#### 3B — Settings (Weeks 11-12)
- [ ] Settings screen with sections
- [ ] Reader settings (mode, zoom, background)
- [ ] Cache management (view size, clear)
- [ ] About dialog
- [ ] Dark/Light theme toggle
- [ ] Material You dynamic theming

#### 3C — UI Polish (Weeks 12-14)
- [ ] Shared element transitions (library → reader)
- [ ] Smooth page transitions
- [ ] Toast/Snackbar system
- [ ] Error handling and retry
- [ ] Empty states with mascot
- [ ] Haptic feedback on interactions
- [ ] Tablet adaptation (3+ column grid)

### Complexity: ⭐⭐⭐☆☆ (Medium-High)

---

## Milestone 4 — OCR & Translation (Weeks 14-20)

**Goal:** OCR display, translation overlay, dan AI integration.

### Deliverables

#### 4A — OCR Display (Weeks 14-16)
- [ ] OCR results screen (per page)
- [ ] Highlight text regions on page
- [ ] Tap region → view original text
- [ ] Confidence indicator

#### 4B — Translation Overlay (Weeks 16-18)
- [ ] Overlay rendering on page
- [ ] Show translated text in bubbles
- [ ] Translation style configuration
- [ ] On-device translation (ML Kit, optional)

#### 4C — AI Provider Integration (Weeks 18-20)
- [ ] API key configuration (EncryptedSharedPreferences)
- [ ] OpenAI-compatible API client (Retrofit)
- [ ] Translation queue and progress
- [ ] Cache for translation results

**Note:** OCR and translation engines are handled server-side or via the same API as desktop. Android primarily DISPLAYS results rather than running heavy ML locally.

### Complexity: ⭐⭐⭐⭐☆ (High)

---

## Milestone 5 — Cloud Sync & Release (Weeks 18-24)

**Goal:** Cloud sync integration dan production release.

### Deliverables

#### 5A — Sync Client (Weeks 18-21)
- [ ] Retrofit client setup
- [ ] JWT auth + refresh
- [ ] Device registration
- [ ] Sync pending changes queue (Room)
- [ ] Push changes to server
- [ ] Pull changes from server
- [ ] Conflict resolution (same as desktop)
- [ ] Background sync (WorkManager)

#### 5B — Sync UI (Weeks 21-22)
- [ ] Sync status in settings
- [ ] Account login/logout
- [ ] Last sync timestamp
- [ ] Manual sync trigger
- [ ] Conflict notification

#### 5C — Release Preparation (Weeks 22-24)
- [ ] App signing (Google Play)
- [ ] ProGuard/R8 optimization
- [ ] App bundle (AAB) generation
- [ ] Play Store listing assets
- [ ] Screenshots and feature graphics
- [ ] Beta testing (Internal / Closed track)

### Complexity: ⭐⭐⭐⭐⭐ (Very High — depends on Cloud API readiness)

---

## Timeline Overview

```
Milestone 1: Foundation    ████████░░░░░░░░░░░░░░░░░░░░  4 weeks
Milestone 2: Core          ░░░░██████████████████░░░░░░  6 weeks (overlap)
Milestone 3: Polish        ░░░░░░░░████████████░░░░░░░░  4 weeks
Milestone 4: OCR/Trans     ░░░░░░░░░░░░████████████░░░░  6 weeks
Milestone 5: Sync/Release  ░░░░░░░░░░░░░░░░████████████  6 weeks
                           ├──────────├──────────├──────────┤
                           Month 1     Month 3     Month 6
```

### Critical Path
```
M1 (4w) → M2 (6w) → M3 (4w) → M4 (6w)
                ↓               ↓
              M5 (6w) ← ← ← ← ←
```

**Total: 24-32 weeks (6-8 months)**

---

## Resource Requirements

| Role | M1 | M2 | M3 | M4 | M5 |
|------|----|----|----|----|----|
| **Android Engineer** | 1 (full) | 1 (full) | 1 (full) | 1 (full) | 1 (full) |
| **UI/UX Designer** | 0.5 | 0.5 | 0 | 0 | 0 |
| **QA Engineer** | 0 | 0 | 0.5 | 0.5 | 1 |
| **Backend** | 0 | 0 | 0 | 0 | 1 (if sync) |
| **Total FTE** | **1.5** | **1.5** | **1.5** | **1.5** | **2.5** |

---

## Risk & Mitigation

| Risk | Impact | Mitigation | Timeline |
|------|--------|------------|----------|
| **CBZ parsing complexity** | Delay M2 | Start with basic ZipFile; optimize later | M2A |
| **Large page images OOM** | Crashes on low-end | SubsamplingScaleImageView; bitmap pooling | M2C |
| **Compose learning curve** | Slow development | Use well-known patterns; avoid custom layouts | M1 |
| **Material You inconsistencies** | Visual bugs | Test on multiple Android versions | M3C |
| **OCR/Translation latency** | Poor UX | Cache aggressively; show loading states | M4 |
| **Cloud sync API not ready** | M5 blocked | Implement sync with mocks; test locally | M5A |
| **Play Store compliance** | Rejection | Review policies early; test with beta | M5C |

---

## Key Milestones

| # | Milestone | Estimated Date | Key Deliverable |
|---|-----------|---------------|-----------------|
| M1 | **Foundation Complete** | Week 4 | App runs with navigation + theming |
| M2 | **Core Features Complete** | Week 10 | Library, Reader, Search, History |
| M3 | **User Experience Complete** | Week 14 | Bookmarks, Settings, Polish |
| M4 | **Advanced Features Complete** | Week 20 | OCR display, Translation overlay |
| M5 | **Production Release** | Week 24-32 | Google Play Store launch |

---

*This roadmap is a living document. Last updated: July 2026.*
