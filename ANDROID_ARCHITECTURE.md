# 📱 Komik AI — Android Architecture

> **Version:** 1.0.0-rc1  
> **Status:** Blueprint / Design Phase  
> **Platform:** Android 8.0 (API 26)+  
> **Target SDK:** Android 15 (API 35)

---

## Table of Contents

1. [Architecture Overview](#architecture-overview)
2. [Feature Classification](#feature-classification)
3. [App Architecture (Clean Architecture)](#app-architecture-clean-architecture)
4. [Navigation & Screen Structure](#navigation--screen-structure)
5. [Local Storage](#local-storage)
6. [Cloud Sync Readiness](#cloud-sync-readiness)
7. [Performance Strategy](#performance-strategy)
8. [Security](#security)
9. [Technology Stack](#technology-stack)
10. [Risks & Mitigations](#risks--mitigations)

---

## Architecture Overview

```
┌──────────────────────────────────────────────────────────────────┐
│                    KOMIK AI ANDROID APP                          │
│                                                                  │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │                  PRESENTATION LAYER                        │   │
│  │  ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌─────────────┐  │   │
│  │  │ Compose  │ │  ViewModels │ │  Navigation  │ │ Screens   │  │   │
│  │  │  UI      │ │ (State)   │ │  (Destinations) │ │           │  │   │
│  │  └────┬─────┘ └────┬─────┘ └──────┬──────┘ └──────┬──────┘  │   │
│  └───────┼─────────────┼──────────────┼───────────────┼─────────┘   │
│          │             │              │               │             │
│  ┌───────┼─────────────┼──────────────┼───────────────┼─────────┐   │
│  │       │             │    DOMAIN LAYER              │         │   │
│  │  ┌────▼─────────────▼──────────────▼───────────────▼────┐    │   │
│  │  │                  Use Cases                           │    │   │
│  │  │  GetComics  LoadPages  AddBookmark  SearchComics    │    │   │
│  │  │  ImportCbz  SyncProgress  TranslatePage             │    │   │
│  │  └──────────────────────┬──────────────────────────────┘    │   │
│  └─────────────────────────┼──────────────────────────────────┘   │
│                            │                                      │
│  ┌─────────────────────────┼──────────────────────────────────┐   │
│  │                         │          DATA LAYER               │   │
│  │  ┌──────────────────────▼──────────────────────────────┐   │   │
│  │  │                   Repositories                       │   │   │
│  │  │  ComicRepository  BookmarkRepository  SettingsRepo  │   │   │
│  │  │  HistoryRepository  ImportRepository  SyncRepo      │   │   │
│  │  └──────┬──────────────────────┬───────────────────────┘   │   │
│  │         │                      │                           │   │
│  │  ┌──────▼──────┐       ┌──────▼──────┐                    │   │
│  │  │  Local Data  │       │  Remote Data │                    │   │
│  │  │  Source      │       │  Source      │                    │   │
│  │  │  (Room DB)   │       │  (Retrofit)  │                    │   │
│  │  └─────────────┘       └─────────────┘                    │   │
│  └──────────────────────────────────────────────────────────┘   │
│                                                                  │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │                 INFRASTRUCTURE LAYER                      │   │
│  │  ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌─────────────┐ │   │
│  │  │ File     │ │ Image    │ │ Database │ │ Preferences │ │   │
│  │  │ System   │ │ Loader   │ │ (Room)   │ │ (DataStore)  │ │   │
│  │  └──────────┘ └──────────┘ └──────────┘ └─────────────┘ │   │
│  └──────────────────────────────────────────────────────────┘   │
└──────────────────────────────────────────────────────────────────┘
```

---

## Feature Classification

### Core Features (v1.0 — Must Have)

| Feature | Priority | Desktop Equivalent | Notes |
|---------|----------|--------------------|-------|
| **Comic Library Browser** | P0 | LibraryBrowser | Grid/list view with sorting, filtering |
| **Comic Reader** | P0 | ReaderView | Page viewer, zoom, navigation |
| **Import CBZ** | P0 | ImportDialog | Local file import |
| **Bookmarks** | P0 | BookmarksView | Add, list, navigate to bookmark |
| **Reading History** | P0 | ContinueReadingView | Continue reading, track progress |
| **Search** | P0 | SearchView | Search by title, author, genre |
| **Settings** | P0 | SettingsView | Theme, reader options, cache management |
| **Dark/Light Theme** | P0 | CSS variables | Material You dynamic theming |

### Optional Features (v1.1 — Nice to Have)

| Feature | Priority | Desktop Equivalent | Notes |
|---------|----------|--------------------|-------|
| **OCR Result Display** | P1 | TranslationOverlay | Show detected text regions |
| **Translation Overlay** | P1 | TranslationOverlay | AI translation display |
| **Batch Manager** | P1 | BatchManager | Simplified mobile version |
| **Series View** | P1 | LibraryBrowser | Group by series |
| **Favorites** | P1 | ComicCard | Star/unstar comics |
| **Import Folder** | P1 | ImportDialog | Multi-file import |

### Future Features (v2.0)

| Feature | Rationale |
|---------|-----------|
| **Cloud Sync** | Requires cloud backend (see Prompt 10) |
| **Bubble Detection** | Heavy ML model, on-device or cloud |
| **Full OCR Engine** | On-device OCR (ML Kit) |
| **AI Translation (on-device)** | ML Kit translation models |
| **Batch Processing** | Background job scheduling |
| **Offline Translation Cache** | Synced from Desktop |

---

## App Architecture (Clean Architecture)

### Package Structure

```
com.komikai/
├── app/
│   ├── KomikAiApplication.kt          ─ Application class
│   ├── MainActivity.kt                ─ Single activity host
│   └── di/                            ─ Dependency Injection
│       ├── AppModule.kt               ─ Global dependencies
│       ├── DatabaseModule.kt          ─ Room DB
│       ├── RepositoryModule.kt        ─ Repository bindings
│       └── NetworkModule.kt           ─ Retrofit/OkHttp
│
├── presentation/
│   ├── navigation/
│   │   ├── NavGraph.kt                ─ Navigation graph
│   │   └── Screen.kt                  ─ Screen destinations
│   ├── theme/
│   │   ├── Theme.kt                   ─ Material You theme
│   │   ├── Color.kt                   ─ Brand colors
│   │   ├── Type.kt                    ─ Typography (Inter font)
│   │   └── Shape.kt                   ─ Shape tokens
│   ├── components/                    ─ Reusable composables
│   │   ├── ComicCard.kt               ─ Card grid item
│   │   ├── ComicGrid.kt              ─ Grid layout
│   │   ├── ProgressBar.kt             ─ Reading progress
│   │   ├── SearchBar.kt              ─ Search input
│   │   ├── EmptyState.kt             ─ Empty state view
│   │   ├── LoadingIndicator.kt       ─ Loading spinner
│   │   ├── ErrorView.kt              ─ Error state
│   │   ├── ConfirmationDialog.kt     ─ Confirm dialog
│   │   └── Toast.kt                   ─ Snackbar wrapper
│   ├── splash/
│   │   └── SplashScreen.kt            ─ Animated splash
│   ├── library/
│   │   ├── LibraryScreen.kt           ─ Library browser
│   │   ├── LibraryViewModel.kt
│   │   └── LibraryUiState.kt
│   ├── reader/
│   │   ├── ReaderScreen.kt            ─ Page viewer
│   │   ├── ReaderViewModel.kt
│   │   ├── ReaderUiState.kt
│   │   └── components/
│   │       ├── PageView.kt            ─ Single page renderer
│   │       ├── ZoomablePage.kt        ─ Pinch-to-zoom
│   │       ├── PageSlider.kt          ─ Bottom page slider
│   │       ├── OverlayView.kt         ─ Translation overlay
│   │       └── ReaderToolbar.kt       ─ Top/bottom bars
│   ├── bookmarks/
│   │   ├── BookmarksScreen.kt
│   │   ├── BookmarksViewModel.kt
│   │   └── BookmarksUiState.kt
│   ├── history/
│   │   ├── HistoryScreen.kt
│   │   ├── HistoryViewModel.kt
│   │   └── HistoryUiState.kt
│   ├── search/
│   │   ├── SearchScreen.kt
│   │   ├── SearchViewModel.kt
│   │   └── SearchUiState.kt
│   ├── settings/
│   │   ├── SettingsScreen.kt
│   │   ├── SettingsViewModel.kt
│   │   └── SettingsUiState.kt
│   └── about/
│       └── AboutDialog.kt             ─ Modal about dialog
│
├── domain/
│   ├── model/
│   │   ├── Comic.kt                   ─ Comic domain model
│   │   ├── Page.kt                    ─ Page domain model
│   │   ├── Bookmark.kt               ─ Bookmark domain model
│   │   ├── ReadingProgress.kt        ─ Reading progress
│   │   ├── Series.kt                 ─ Series domain model
│   │   └── SearchResult.kt           ─ Search result
│   ├── repository/
│   │   ├── ComicRepository.kt        ─ Interface
│   │   ├── BookmarkRepository.kt     ─ Interface
│   │   ├── HistoryRepository.kt      ─ Interface
│   │   ├── SettingsRepository.kt     ─ Interface
│   │   └── SyncRepository.kt         ─ Interface (future)
│   └── usecase/
│       ├── GetComicsUseCase.kt
│       ├── GetComicByIdUseCase.kt
│       ├── SearchComicsUseCase.kt
│       ├── AddBookmarkUseCase.kt
│       ├── RemoveBookmarkUseCase.kt
│       ├── GetBookmarksUseCase.kt
│       ├── UpdateReadingProgressUseCase.kt
│       ├── GetReadingHistoryUseCase.kt
│       ├── ImportComicUseCase.kt
│       └── GetSettingsUseCase.kt
│
├── data/
│   ├── local/
│   │   ├── db/
│   │   │   ├── KomikAiDatabase.kt    ─ Room database
│   │   │   ├── dao/
│   │   │   │   ├── ComicDao.kt
│   │   │   │   ├── SeriesDao.kt
│   │   │   │   ├── PageDao.kt
│   │   │   │   ├── BookmarkDao.kt
│   │   │   │   ├── HistoryDao.kt
│   │   │   │   └── OCRBlockDao.kt
│   │   │   └── entity/
│   │   │       ├── ComicEntity.kt
│   │   │       ├── SeriesEntity.kt
│   │   │       ├── PageEntity.kt
│   │   │       ├── BookmarkEntity.kt
│   │   │       ├── HistoryEntity.kt
│   │   │       └── OCRBlockEntity.kt
│   │   ├── datastore/
│   │   │   └── UserPreferences.kt    ─ DataStore preferences
│   │   └── cache/
│   │       ├── ThumbnailCache.kt     ─ Disk cache for covers
│   │       ├── PageImageCache.kt     ─ LRU cache for pages
│   │       └── TranslationCache.kt   ─ Translation cache
│   ├── remote/
│   │   ├── api/
│   │   │   ├── KomikAiApi.kt          ─ Retrofit interface (future)
│   │   │   ├── dto/                   ─ API DTOs
│   │   │   └── interceptor/
│   │   │       └── AuthInterceptor.kt ─ JWT interceptor
│   │   └── sync/
│   │       └── SyncManager.kt         ─ Sync orchestrator
│   └── repository/                   ─ Implementations
│       ├── ComicRepositoryImpl.kt
│       ├── BookmarkRepositoryImpl.kt
│       ├── HistoryRepositoryImpl.kt
│       ├── SettingsRepositoryImpl.kt
│       └── SyncRepositoryImpl.kt
│
└── infrastructure/
    ├── file/
    │   ├── ComicFileManager.kt        ─ CBZ extraction
    │   └── FileSystemHelper.kt        ─ File operations
    ├── image/
    │   ├── ImageLoader.kt             ─ Coil/Glide config
    │   └── PageRenderer.kt            ─ Page rendering
    └── security/
        ├── EncryptedStorage.kt        ─ EncryptedSharedPreferences
        └── TokenManager.kt            ─ JWT token storage
```

---

## Navigation & Screen Structure

### Navigation Graph

```
SplashScreen
    │
    ▼
OnboardingScreen (first launch only)
    │
    ▼
MainScreen
    ├── BottomNavigation:
    │   ├── LibraryScreen (tab: library)
    │   ├── RecentScreen (tab: history)
    │   ├── SearchScreen (tab: search)
    │   └── SettingsScreen (tab: settings)
    │
    ├── → ReaderScreen (full screen, no bottom nav)
    │       ├── OverlayView (translation overlay)
    │       ├── BookmarkDialog
    │       ├── PageSlider
    │       └── ↲ Back to previous screen
    │
    ├── → BookmarksScreen (from library, settings)
    ├── → AboutDialog (modal)
    └── → ImportScreen (file picker)
```

### Screen Details

| Screen | Navigation | Layout | Back Behavior |
|--------|------------|--------|---------------|
| **SplashScreen** | Auto → Onboarding or Main | Centered logo + progress | Exit app |
| **OnboardingScreen** | → Main (once) | Pager with 3 slides | Exit app |
| **MainScreen** | Host | Scaffold + BottomNav + Content | Exit app |
| **LibraryScreen** | → Reader, Bookmarks, Import | Grid/LazyVerticalGrid | — |
| **RecentScreen** | → Reader | LazyColumn | — |
| **SearchScreen** | → Reader | SearchBar + LazyColumn | — |
| **SettingsScreen** | → About | LazyColumn with sections | — |
| **ReaderScreen** | Full screen | PageView + Overlays + Toolbars | → Previous screen |
| **BookmarksScreen** | → Reader | LazyColumn | → Previous screen |

---

## Local Storage

### Room Database Schema

```kotlin
@Database(
    entities = [
        ComicEntity::class,
        SeriesEntity::class,
        PageEntity::class,
        BookmarkEntity::class,
        HistoryEntity::class,
        OCRBlockEntity::class,
        TranslationEntity::class,
        SyncPendingChange::class,
        SyncMetadata::class,
    ],
    version = 1,
    exportSchema = true
)
abstract class KomikAiDatabase : RoomDatabase() {
    abstract fun comicDao(): ComicDao
    abstract fun seriesDao(): SeriesDao
    abstract fun pageDao(): PageDao
    abstract fun bookmarkDao(): BookmarkDao
    abstract fun historyDao(): HistoryDao
    abstract fun ocrBlockDao(): OCRBlockDao
    abstract fun syncDao(): SyncDao
}
```

### Entity Design (Key Entities)

```kotlin
@Entity(tableName = "comics")
data class ComicEntity(
    @PrimaryKey(autoGenerate = true) val id: Long = 0,
    val seriesId: Long?,
    val title: String,
    val filePath: String,
    val fileFormat: String,
    val fileSize: Long?,
    val pageCount: Int,
    val author: String?,
    val genre: String?,
    val volume: String?,
    val chapter: String?,
    val language: String?,
    val isFavorite: Boolean = false,
    val coverThumbPath: String?,
    val lastReadPage: Int?,
    val bookmarkCount: Int = 0,
    val addedAt: Long = System.currentTimeMillis(),
    val updatedAt: Long = System.currentTimeMillis()
)

@Entity(
    tableName = "bookmarks",
    indices = [Index(value = ["comicId", "pageNumber"], unique = true)]
)
data class BookmarkEntity(
    @PrimaryKey(autoGenerate = true) val id: Long = 0,
    val comicId: Long,
    val pageNumber: Int,
    val label: String?,
    val createdAt: Long = System.currentTimeMillis()
)

@Entity(
    tableName = "reading_history",
    foreignKeys = [ForeignKey(
        entity = ComicEntity::class,
        parentColumns = ["id"],
        childColumns = ["comicId"],
        onDelete = ForeignKey.CASCADE
    )]
)
data class HistoryEntity(
    @PrimaryKey val comicId: Long,
    val lastPage: Int = 1,
    val totalPages: Int = 0,
    val completed: Boolean = false,
    val lastReadAt: Long = System.currentTimeMillis()
)
```

### Cache Strategy

| Cache | Technology | Size Limit | Eviction Policy |
|-------|-----------|------------|-----------------|
| **Thumbnail Cache** | Disk (Coil) | 100 MB | LRU |
| **Page Images** | Disk + Memory | 200 MB / 50 MB | LRU + trim on low memory |
| **OCR Cache** | Room (translations table) | — | By comic deletion |
| **Translation Cache** | Room (translation_cache) | 500 entries | LRU |
| **Image Processing** | Temp directory | Auto-clean | On app exit |

---

## Cloud Sync Readiness

### Architecture Integration Points

```
┌──────────────────────────────────────────────────────────────────┐
│                    SYNC INTEGRATION POINTS                       │
│                                                                  │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │                   SyncManager (SyncManager.kt)            │   │
│  │  ┌──────────────┐  ┌──────────────┐  ┌────────────────┐ │   │
│  │  │ AuthManager  │  │ SyncQueue    │  │ ConflictResolve │ │   │
│  │  └──────┬───────┘  └──────┬───────┘  └───────┬────────┘ │   │
│  └─────────┼─────────────────┼───────────────────┼──────────┘   │
│            │                 │                   │              │
│  ┌─────────▼─────────────────▼───────────────────▼──────────┐   │
│  │                     Repository Layer                      │   │
│  │  ComicRepository ─── LocalDataSource + RemoteDataSource   │   │
│  └──────────────────────────────────────────────────────────┘   │
│                                                                  │
│  Sync Triggers:                                                  │
│  • On bookmark create → enqueue sync pending change             │
│  • On reading progress update → enqueue sync pending change     │
│  • On settings change → enqueue sync pending change             │
│  • On app foreground → trigger sync                             │
│  • Periodic background sync (WorkManager, every 30 min)        │
│  • Manual sync button in Settings                               │
└──────────────────────────────────────────────────────────────────┘
```

### Data to Sync

| Entity | Sync Direction | Priority | Strategy |
|--------|---------------|----------|----------|
| Bookmarks | Bidirectional | High | Last-Write-Wins |
| Reading Progress | Bidirectional | High | Highest page wins |
| Settings | Bidirectional | Medium | Last-Write-Wins |
| Favorites | Bidirectional | Medium | Set merge |
| Books Metadata | Download only | Low | Server authoritative |

---

## Performance Strategy

### Image Loading
```kotlin
// Using Coil for efficient image loading
ImageRequest.Builder(context)
    .data(pageImageUri)
    .crossfade(true)
    .size(Size.ORIGINAL)  // Let SubsamplingScaleImageView handle zoom
    .memoryCachePolicy(CachePolicy.ENABLED)
    .diskCachePolicy(CachePolicy.ENABLED)
    .build()
```

### Lazy Loading
- `LazyVerticalGrid` for library grid (recycler view equivalent)
- `LazyColumn` for bookmarks, history, search results
- Pagination with Paging 3 for large libraries
- Preload adjacent pages in reader (2 ahead, 2 behind)

### Memory Management
- `ComponentActivity`'s `onTrimMemory` callback for cache clearing
- SubsamplingScaleImageView for large images (tile-based loading)
- Bitmap pool with Coil's built-in memory cache
- Auto-clear cache when device storage < 10%

### Offline Reading
- Comics are stored locally after import (no streaming)
- CBZ files extracted to app's internal storage
- All metadata in Room DB (fully functional offline)
- Sync queue persists pending changes for when online

### Battery Optimization
- Background sync via WorkManager with battery not low constraint
- No continuous network polling
- Image processing deferred to when charging
- Use `setExpedited()` for critical sync operations

---

## Security

### Secure Storage

| Data | Storage Method | Encryption |
|------|---------------|------------|
| **API Keys** | EncryptedSharedPreferences | AES-256 GCM |
| **JWT Tokens** | EncryptedSharedPreferences | AES-256 GCM |
| **User Preferences** | DataStore (file-based) | — |
| **Comic Files** | App internal storage | — |
| **Thumbnails** | App cache directory | — |

### Biometric Authentication (Optional)
```kotlin
// Optional biometric lock for app launch
val biometricPrompt = BiometricPrompt(
    activity,
    executor,
    authenticationCallback
)

val promptInfo = BiometricPrompt.PromptInfo.Builder()
    .setTitle("Unlock Komik AI")
    .setSubtitle("Verify your identity to continue")
    .setAllowedAuthenticators(
        BiometricManager.Authenticators.BIOMETRIC_STRONG or
        BiometricManager.Authenticators.DEVICE_CREDENTIAL
    )
    .build()
```

### Network Security
- Certificate pinning via OkHttp (future)
- TLS 1.3 for all API calls
- No HTTP fallback
- Network security config for Android

---

## Technology Stack

| Layer | Technology | Justification |
|-------|-----------|---------------|
| **Language** | Kotlin 2.0+ | Modern, concise, Google preferred |
| **UI Framework** | Jetpack Compose | Declarative, modern, Material You |
| **Architecture** | MVVM + Clean Architecture | Separation of concerns, testable |
| **DI** | Hilt / Koin | Standard Android DI |
| **Database** | Room | Type-safe SQLite, Coroutines support |
| **Navigation** | Compose Navigation | Type-safe, deep linking |
| **Image Loading** | Coil | Kotlin-first, Compose support, lightweight |
| **Image Viewer** | SubsampingScaleImageView | Efficient large image zoom |
| **HTTP Client** | Retrofit + OkHttp (future) | Standard, well-tested |
| **Async** | Kotlin Coroutines + Flow | Structured concurrency |
| **Background Work** | WorkManager | Reliable, constraint-aware scheduling |
| **Preferences** | DataStore | Coroutine-based, type-safe |
| **Security** | EncryptedSharedPreferences | Android KeyStore backed |
| **File Parsing** | CBZ extractor (Java Zip) | Built into Java standard library |
| **Testing** | JUnit, MockK, Compose Test | Standard Android testing |

---

## Risks & Mitigations

| Risk | Impact | Mitigation |
|------|--------|------------|
| **Large CBZ files** | Memory pressure | SubsamplingScaleImageView; lazy page loading |
| **Various comic formats** | Incompatible | Support CBZ + folder; reject others with clear message |
| **Screen rotation** | State loss | ViewModel with saved state handle |
| **Low-end devices** | Poor performance | Disable animations; reduce cache; trim images |
| **Large libraries** | Slow load | Paging 3; indexed Room queries; lazy grid |
| **Background sync conflicts** | Data inconsistency | Same conflict resolution as desktop (Last-Write-Wins) |
| **Android fragmentation** | UI inconsistencies | Compose with Material You; adaptive layouts |
| **App size** | Large APK | R8/ProGuard; dynamic delivery for OCR models |

---

*This document is a living blueprint. Last updated: July 2026.*
