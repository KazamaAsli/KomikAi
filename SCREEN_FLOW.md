# 📱 Komik AI — Screen Flow & Navigation

> **Version:** 1.0.0-rc1  
> **Status:** Blueprint / Design Phase  
> **Platform:** Android 8.0+

---

## Table of Contents

1. [Navigation Graph](#navigation-graph)
2. [Screen Descriptions](#screen-descriptions)
3. [Bottom Navigation](#bottom-navigation)
4. [Reader Screen](#reader-screen)
5. [Dialogs & Modals](#dialogs--modals)
6. [Empty States](#empty-states)
7. [Loading States](#loading-states)
8. [Error States](#error-states)
9. [Animation & Transition](#animation--transition)

---

## Navigation Graph

```
                                ┌──────────────────┐
                                │   SplashScreen   │
                                │  (Logo + Load)   │
                                └────────┬─────────┘
                                         │
                                    ┌────▼─────┐
                                    │ First    │
                                    │ Launch?  │
                                    └──┬───┬───┘
                                  Yes │   │ No
                                     ▼   ▼
                            ┌──────────┐ ┌──────────┐
                            │Onboarding│ │  Main    │
                            │  (3 pgs) │ │  Screen  │
                            └────┬─────┘ └────┬─────┘
                                 │             │
                                 └──────┬──────┘
                                        ▼
                            ┌────────────────────┐
                            │     MainScreen     │
                            │  BottomNavigation  │
                            │                    │
                            │ ┌──┐ ┌──┐ ┌──┐ ┌─┐│
                            │ │📚│ │📖│ │🔍│ │⚙││
                            │ │Lib│ │Rec│ │Srch│ │Stg│
                            │ └──┘ └──┘ └──┘ └─┘│
                            └────────┬───────────┘
                                     │
                    ┌────────────────┼──────────────────┐
                    │                │                   │
              ┌─────▼─────┐   ┌──────▼──────┐    ┌──────▼──────┐
              │ Library    │   │   Recent    │    │   Search    │
              │ Screen     │   │   Screen    │    │   Screen    │
              └─────┬──────┘   └──────┬──────┘    └──────┬──────┘
                    │                │                   │
                    │ Select Comic   │ Select Comic      │ Select Comic
                    │                │                   │
                    └────────────────┼───────────────────┘
                                     │
                            ┌────────▼────────┐
                            │   ReaderScreen  │
                            │  (Full Screen)  │
                            │                 │
                            │  ← Back Button  │
                            └────────┬────────┘
                                     │
                            ┌────────▼────────┐
                            │  Previous Screen│
                            │ (Library/Recent)│
                            └─────────────────┘
```

---

## Screen Descriptions

### 1. SplashScreen

**Purpose:** Brand showcase + initialization

```
┌──────────────────────────────────┐
│  ┌────────────────────────────┐  │
│  │     ┌──────────────┐      │  │
│  │     │  Komik AI    │      │  │
│  │     │   Logo SVG   │      │  │
│  │     └──────────────┘      │  │
│  │  KOMIK AI                 │  │
│  │  Read Smarter with AI     │  │
│  │                          │  │
│  │  ████████░░░░░░░░░░░░    │  │
│  │     Loading...            │  │
│  │                          │  │
│  │  v1.0.0                  │  │
│  └────────────────────────┘  │  │
└──────────────────────────────────┘
```

**Elements:**
- Full-screen centered layout
- Animated SVG logo (same as desktop splash)
- App name + slogan
- Progress bar (auto-animate, ~1.5s)
- Version text at bottom
- Auto-dismiss → Onboarding or Main

**States:** Loading → Complete → Navigate

---

### 2. OnboardingScreen

**Purpose:** Introduce features (first launch only)

```
┌──────────────────────────────────┐
│  ┌────────────────────────────┐  │
│  │    Page Indicator (●●○)    │  │
│  │                            │  │
│  │   ┌──────────────────┐    │  │
│  │   │  [Mascot Robot]  │    │  │  Page 1: Welcome
│  │   │  + AI Bubble     │    │  │
│  │   └──────────────────┘    │  │
│  │                            │  │
│  │ Welcome to Komik AI        │  │
│  │ Read comics from any       │  │
│  │ language, anywhere.        │  │
│  │                            │  │
│  │     [Skip]  [Next]         │  │
│  └────────────────────────────┘  │
└──────────────────────────────────┘
```

**Pages (3):**
1. **Welcome** — Logo + "Welcome to Komik AI" + tagline
2. **Features** — Book icons + "Import, read, and organize comics"  
3. **Ready** — Checkmark + "Your comic adventure awaits"

**Controls:** Swipe left/right, Skip button, Next/Get Started button

---

### 3. MainScreen

**Purpose:** App shell with bottom navigation

```
┌──────────────────────────────────┐
│  ┌────────────────────────────┐  │
│  │  Search Bar (optional)     │  │
│  └────────────────────────────┘  │
│                                  │
│         Screen Content           │
│         (varies by tab)          │
│                                  │
│                                  │
│                                  │
│                                  │
│  ┌────────────────────────────┐  │
│  │ 📚 Library │ 📖 Recent │  │  │
│  │ 🔍 Search │ ⚙️ Settings │  │  │
│  └────────────────────────────┘  │
└──────────────────────────────────┘
```

---

### 4. LibraryScreen

**Purpose:** Browse comic collection

```
┌──────────────────────────────────┐
│  📚 Library              [🔍]  │  <- Top bar
│                                  │
│  [All] [Favorites] [Series]     │  <- Filter chips
│                                  │
│  ┌────┐ ┌────┐ ┌────┐ ┌────┐  │
│  │Cover│ │Cover│ │Cover│ │Cover│  │  <- 2-column grid
│  ├────┤ ├────┤ ├────┤ ├────┤  │
│  │Titl│ │Titl│ │Titl│ │Titl│  │
│  └────┘ └────┘ └────┘ └────┘  │
│  ┌────┐ ┌────┐                  │
│  │Cover│ │Cover│                │  <- Paginated
│  ├────┤ ├────┤                  │
│  │Titl│ │Titl│                  │
│  └────┘ └────┘                  │
│                                  │
│  Bottom Navigation               │
└──────────────────────────────────┘
```

**Features:**
- `LazyVerticalGrid` with 2 columns (phone) / 3+ (tablet)
- Pull-to-refresh
- Filter chips: All, Favorites, Series
- Sort: Recent, Title, Author
- Long press → Context menu (Favorite, Bookmark, Delete)
- Tap → ReaderScreen
- Search icon → SearchScreen

**States:**
- **Loading:** Skeleton shimmer (8 cards)
- **Empty:** Robot mascot + "No comics yet" + Import button
- **Error:** Error message + Retry button
- **Content:** Comic grid

---

### 5. RecentScreen (History)

**Purpose:** Continue reading

```
┌──────────────────────────────────┐
│  📖 Continue Reading            │  <- Top bar
│                                  │
│  In Progress                     │  <- Section header
│  ┌────────────────────────────┐  │
│  │ [Cover] One Piece v1      │  │  <- List item
│  │ Page 42 of 200    ██░░ 21%│  │
│  ├────────────────────────────┤  │
│  │ [Cover] Naruto v5         │  │
│  │ Page 180 of 190  ████ 95% │  │
│  └────────────────────────────┘  │
│                                  │
│  Completed                       │  <- Section header
│  ┌────────────────────────────┐  │
│  │ ✅ One Piece v2           │  │
│  │ Completed · 200 pages     │  │
│  └────────────────────────────┘  │
│                                  │
│  Bottom Navigation               │
└──────────────────────────────────┘
```

**States:**
- **Loading:** Skeleton list items
- **Empty:** Robot mascot + "No reading history yet"  
- **Content:** Grouped by In Progress / Completed

---

### 6. SearchScreen

**Purpose:** Full-text comic search

```
┌──────────────────────────────────┐
│  🔍                              │  <- Top bar
│  ┌────────────────────────────┐  │
│  │🔍 Search comics...     [X]│  │  <- Search input
│  └────────────────────────────┘  │
│                                  │
│  Search results (3 found):       │
│  ┌────────────────────────────┐  │
│  │ [Cover] One Piece v1      │  │
│  │ By Oda · Shonen           │  │
│  ├────────────────────────────┤  │
│  │ [Cover] One Piece v2      │  │
│  │ By Oda · Shonen           │  │
│  └────────────────────────────┘  │
│                                  │
│          (empty state)           │
│     🔍 Search your library      │
│     Type to search by title,     │
│     author, or genre             │
│                                  │
└──────────────────────────────────┘
```

**States:**
- **Idle:** Hint text
- **Searching:** Loading indicator
- **Results:** Comic cards list
- **Empty:** "No results found" + suggestion

---

### 7. ReaderScreen

**Purpose:** Read comic pages

```
┌──────────────────────────────────┐
│  ← One Piece v1    [≡] [⋮]     │  <- Top bar (auto-hide)
├──────────────────────────────────┤
│                                  │
│                                  │
│         ┌────────────┐          │
│         │            │          │  <- Page content
│         │  Page      │          │     Zoomable
│         │  Image     │          │     Subsampling
│         │            │          │
│         └────────────┘          │
│                                  │
│  [◄]                      [►]   │  <- Nav zones (tap)
│                                  │
├──────────────────────────────────┤
│  [≡]  Page 42 / 200  ──────●──  │  <- Bottom bar
│  [🔖] [🔍] [🔎] [−] [+ 100%]  │     (auto-hide)
└──────────────────────────────────┘
```

**Features:**
- Pinch-to-zoom (SubsamplingScaleImageView)
- Double-tap to zoom toggle
- Swipe or tap zones (left/right 15%) to navigate
- Bottom slider for quick page navigation
- Top bar: Back, Title, Options menu
- Bottom bar: Bookmarks, Search, Zoom controls
- Auto-hide bars after 3 seconds of inactivity
- Show overlay → Translation regions overlay

**Reader Modes:**
- Single page (default)
- Scroll mode (vertical continuous)

**States:**
- **Loading:** Skeleton + progress indicator
- **Error:** Error message + retry
- **Content:** Page with optional overlay

---

### 8. BookmarksScreen

**Purpose:** Manage bookmarks

```
┌──────────────────────────────────┐
│  🔖 Bookmarks (5)               │  <- Top bar
│                                  │
│  ┌────────────────────────────┐  │
│  │ 🔖 One Piece v1            │  │
│  │ Page 42 - "Chapter reveal" │  │
│  │                     [Remove]│  │
│  ├────────────────────────────┤  │
│  │ 🔖 Naruto v5               │  │
│  │ Page 180                   │  │
│  │                     [Remove]│  │
│  └────────────────────────────┘  │
│                                  │
│  Empty: No bookmarks yet         │
│  Tap 🔖 while reading to save   │
│                                  │
└──────────────────────────────────┘
```

---

### 9. SettingsScreen

**Purpose:** App configuration

```
┌──────────────────────────────────┐
│  ⚙️ Settings                     │  <- Top bar
│                                  │
│  ┌─── Reading ───────────────┐  │
│  │ Display Mode     [Single ▾]│  │
│  │ Zoom Default     [Fit W ▾] │  │
│  │ Background    [Dark ▾]     │  │
│  └────────────────────────────┘  │
│  ┌─── Storage ───────────────┐  │
│  │ Cache Size:      245 MB   │  │
│  │ [Clear Cache]             │  │
│  └────────────────────────────┘  │
│  ┌─── About ────────────────┐  │
│  │ Version:    1.0.0-rc1   │  │
│  │ [About Komik AI]          │  │
│  │ Licenses                  │  │
│  └────────────────────────────┘  │
│                                  │
└──────────────────────────────────┘
```

---

## Dialogs & Modals

### BookmarkDialog
```
┌──────────────────────┐
│  🔖 Add Bookmark     │
│                      │
│  Page 42             │
│  ┌──────────────────┐│
│  │ Label (optional)  ││
│  └──────────────────┘│
│                      │
│  [Cancel]  [Save]    │
└──────────────────────┘
```

### AboutDialog
```
┌──────────────────────┐
│   ┌────────────────┐ │
│   │  Komik AI Logo │ │
│   └────────────────┘ │
│   Komik AI           │
│   Read Smarter with  │
│   AI                 │
│                      │
│   Version: 1.0.0-rc1 │
│   Build: 2026.07     │
│   License: MIT       │
│                      │
│   A modern, AI-powered│
│   comic reader with   │
│   translation, OCR... │
│                      │
│   © 2026 Komik AI  [Close]│
└──────────────────────┘
```

### ConfirmationDialog (for delete, clear cache)
```
┌──────────────────────┐
│  ⚠️ Delete Comic     │
│                      │
│  Are you sure you    │
│  want to delete      │
│  "One Piece v1"?     │
│                      │
│  [Cancel]  [Delete]  │
└──────────────────────┘
```

---

## Empty States

| Screen | Icon | Title | Message | Action |
|--------|------|-------|---------|--------|
| **Library** | Robot + Book | "No comics yet" | "Import your first comic to get started" | [Import CBZ] button |
| **Recent** | Robot + Clock | "No reading history" | "Start reading a comic to see your history" | [Browse Library] button |
| **Bookmarks** | Robot + Bookmark | "No bookmarks yet" | "Tap the bookmark icon while reading to save" | — |
| **Search** | Robot + Magnifier | "Search your library" | "Type to search by title, author, or genre" | — |
| **Search Results** | Robot + Question | "No results found" | "Try a different search term" | — |

---

## Loading States

| Component | Loading Pattern | Duration |
|-----------|----------------|----------|
| **Library Grid** | Skeleton shimmer (8 cards in grid) | Until data loaded |
| **Recent List** | Skeleton shimmer (3 list items) | Until data loaded |
| **Search Results** | Circular progress below search bar | Until results return |
| **Reader Page** | Page skeleton + "Loading page..." text | Until image decoded |
| **Import** | Progress bar with file name + ETA | Until import completes |
| **Sync** | Small sync icon animation in status bar | Until sync completes |

---

## Error States

| Scenario | Display | Action |
|----------|---------|--------|
| **Failed to load library** | Error icon + "Could not load library" | [Retry] button |
| **Failed to open comic** | Error icon + "Could not open comic" | [Try Again] or [Back] |
| **Failed to import** | Error dialog with error message | [Dismiss] |
| **No storage space** | Warning dialog | [Clear Cache] |
| **Network error (sync)** | Snackbar: "Sync failed. Will retry later." | [Retry Now] action |

---

## Animation & Transition

| Transition | Animation | Duration | Easing |
|------------|-----------|----------|--------|
| **Splash → Main** | Fade out splash + fade in main | 400ms | FastOutLinearIn |
| **Screen navigation** | Slide in/out (default) | 300ms | StandardEasing |
| **Library → Reader** | Shared element (cover) + fade | 350ms | DecelerateEase |
| **Reader → Library** | Reverse shared element | 350ms | AccelerateEase |
| **Bottom nav switch** | Fade (crossfade) | 200ms | LinearEasing |
| **Dialog show** | Scale + fade in | 200ms | OvershootEasing |
| **Dialog hide** | Scale + fade out | 150ms | LinearEasing |
| **Toast/Snackbar** | Slide up + fade | 300ms | DecelerateEase |
| **Empty state** | Fade in on first load | 400ms | LinearEasing |
| **List items** | Sequential fade in | 50ms/item | LinearEasing |

---

*This document is a living blueprint. Last updated: July 2026.*
