import React, { useState, useEffect, useCallback, useRef } from 'react';
import { convertFileSrc } from '@tauri-apps/api/core';
import { Sidebar } from './components/Layout/Sidebar';
import { ErrorBoundary } from './components/Common/ErrorBoundary';
import { LoadingSpinner } from './components/Common/LoadingSpinner';
import { SplashScreen } from './components/Common/SplashScreen';
import { AboutDialog } from './components/Common/AboutDialog';
import { ReaderView } from './components/Reader/ReaderView';
import { useLibraryStore } from './stores/libraryStore';
import { useHistoryStore } from './stores/historyStore';
import { useBookmarkStore } from './stores/bookmarkStore';
import { useSettingsStore } from './stores/settingsStore';
import { useReaderStore } from './stores/readerStore';
import { useImportStore } from './stores/importStore';
import { useImportProgress } from './hooks/useTauriEvent';
import { BatchManager } from './components/BatchManager/BatchManager';
import { LibraryBrowser } from './components/Library/LibraryBrowser';
import type { ComicDTO, SearchResult } from './types';
import './styles/variables.css';
import './App.css';

// ─── Utility: Notification Toast ──────────────────────────────────────────

interface Toast {
  id: number;
  message: string;
  type: 'success' | 'error' | 'info';
}

// ─── Helper: format file size ─────────────────────────────────────────────

function formatFileSize(bytes: number | null | undefined): string {
  if (bytes == null) return '';
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

// ─── Comic Cover ──────────────────────────────────────────────────────────

const ComicCover: React.FC<{
  comic: ComicDTO;
  showActions?: boolean;
  onFavorite?: (id: number) => void;
  onDelete?: (comic: ComicDTO) => void;
}> = ({ comic, showActions, onFavorite, onDelete }) => (
  <div className="comic-cover">
    {comic.cover_thumb_path ? (
      <img src={convertFileSrc(comic.cover_thumb_path)} alt={comic.title} loading="lazy" />
    ) : (
      <div className="comic-cover-placeholder">
        <span>📘</span>
      </div>
    )}
    {showActions && (
      <div className="comic-card-actions">
        <button
          className={`comic-card-action-btn ${comic.is_favorite ? 'fav-btn-active' : ''}`}
          onClick={(e) => {
            e.stopPropagation();
            onFavorite?.(comic.id);
          }}
          title={comic.is_favorite ? 'Remove from Favorites' : 'Add to Favorites'}
        >
          {comic.is_favorite ? '★' : '☆'}
        </button>
        {onDelete && (
          <button
            className="comic-card-action-btn delete"
            onClick={(e) => {
              e.stopPropagation();
              onDelete(comic);
            }}
            title="Delete from Library"
          >
            🗑
          </button>
        )}
      </div>
    )}
  </div>
);

// ─── Comic Card ───────────────────────────────────────────────────────────

const ComicCard: React.FC<{
  comic: ComicDTO;
  onClick: () => void;
  onFavorite?: (id: number) => void;
  onDelete?: (comic: ComicDTO) => void;
}> = ({ comic, onClick, onFavorite, onDelete }) => (
  <div className="comic-card" onClick={onClick} style={{ position: 'relative' }}>
    <ComicCover comic={comic} showActions onFavorite={onFavorite} onDelete={onDelete} />
    <div className="comic-info">
      <h4 className="comic-title">{comic.title}</h4>
      <p className="comic-meta">
        {comic.page_count} pages
        {comic.series_title && ` · ${comic.series_title}`}
        {comic.volume && ` · Vol. ${comic.volume}`}
        {comic.chapter && ` · Ch. ${comic.chapter}`}
      </p>
      <p className="comic-meta" style={{ fontSize: 11 }}>
        {comic.author && `By ${comic.author}`}
        {comic.file_size != null && ` · ${formatFileSize(comic.file_size)}`}
        {comic.is_favorite && ` · ★`}
      </p>
      {comic.last_read_page != null && comic.last_read_page > 0 && (
        <div className="progress-bar">
          <div
            className="progress-fill"
            style={{
              width: `${Math.min(
                Math.round((comic.last_read_page / comic.page_count) * 100),
                100
              )}%`,
            }}
          />
        </div>
      )}
    </div>
  </div>
);

// ─── Continue Reading View ────────────────────────────────────────────────

const ContinueReadingView: React.FC = () => {
  const { recentHistory, isLoading, loadRecentHistory } = useHistoryStore();
  const { openComic } = useReaderStore();
  const { getComic, selectComic } = useLibraryStore();

  useEffect(() => {
    loadRecentHistory();
  }, []);

  if (isLoading) return <LoadingSpinner message="Loading history..." />;

  if (recentHistory.length === 0) {
    return (
      <div className="empty-state">
        <span className="empty-icon">📖</span>
        <h3>No reading history</h3>
        <p>Start reading a comic to see your history here</p>
      </div>
    );
  }

  return (
    <div className="library-view">
      <div className="library-header">
        <h2>Continue Reading</h2>
      </div>
      {recentHistory.filter(item => !item.completed).length > 0 && (
        <>
          <h3 style={{ fontSize: 16, fontWeight: 600, margin: '0 0 var(--spacing-md)' }}>
            In Progress
          </h3>
          <div className="history-list">
            {recentHistory.filter(item => !item.completed).map((item) => (
              <div
                key={item.id}
                className="history-item"
                onClick={async () => {
                  try {
                    const comic = await getComic(item.comic_id);
                    selectComic(comic);
                    openComic(comic);
                  } catch (e) {
                    console.error('Failed to open comic:', e);
                  }
                }}
              >
                {item.comic_cover && (
                  <div style={{ width: 48, height: 64, marginRight: 12, borderRadius: 4, overflow: 'hidden', flexShrink: 0 }}>
                    <img src={convertFileSrc(item.comic_cover)} alt="" style={{ width: '100%', height: '100%', objectFit: 'cover' }} />
                  </div>
                )}
                <div className="history-info">
                  <h4>{item.comic_title}</h4>
                  <p>
                    Page {item.last_page} of {item.total_pages}
                  </p>
                  <div className="progress-bar">
                    <div
                      className="progress-fill"
                      style={{ width: `${item.progress_percent.toFixed(0)}%` }}
                    />
                  </div>
                </div>
                <span className="history-percent">
                  {item.progress_percent.toFixed(0)}%
                </span>
              </div>
            ))}
          </div>
        </>
      )}
      {recentHistory.filter(item => item.completed).length > 0 && (
        <>
          <h3 style={{ fontSize: 16, fontWeight: 600, margin: '24px 0 var(--spacing-md)' }}>
            Completed
          </h3>
          <div className="history-list">
            {recentHistory.filter(item => item.completed).map((item) => (
              <div
                key={item.id}
                className="history-item"
                onClick={async () => {
                  try {
                    const comic = await getComic(item.comic_id);
                    selectComic(comic);
                    openComic(comic);
                  } catch (e) {
                    console.error('Failed to open comic:', e);
                  }
                }}
              >
                <div className="history-info">
                  <h4>{item.comic_title}</h4>
                  <p>✅ Completed · {item.total_pages} pages</p>
                </div>
                <span className="history-percent">100%</span>
              </div>
            ))}
          </div>
        </>
      )}
    </div>
  );
};

// ─── Bookmarks View ───────────────────────────────────────────────────────

const BookmarksView: React.FC = () => {
  const { allBookmarks, isLoading, loadAllBookmarks, removeBookmark } = useBookmarkStore();
  const { openComic } = useReaderStore();
  const { getComic, selectComic } = useLibraryStore();

  // Load all bookmarks across comics
  useEffect(() => {
    loadAllBookmarks();
  }, []);

  const handleOpenBookmark = async (comicId: number, pageNumber: number) => {
    try {
      const comic = await getComic(comicId);
      selectComic(comic);
      openComic(comic);
      // Navigate to specific page
      const { navigateToPage } = useReaderStore.getState();
      setTimeout(() => navigateToPage(pageNumber), 200);
    } catch (e) {
      console.error('Failed to open bookmark:', e);
    }
  };

  const handleRemoveBookmark = async (bookmarkId: number) => {
    try {
      await removeBookmark(bookmarkId);
    } catch (e) {
      console.error('Failed to remove bookmark:', e);
    }
  };

  if (isLoading) return <LoadingSpinner message="Loading bookmarks..." />;

  if (allBookmarks.length === 0) {
    return (
      <div className="bookmarks-view">
        <div className="bookmarks-header">
          <h2>Bookmarks</h2>
        </div>
        <div className="empty-state">
          <span className="empty-icon">🔖</span>
          <h3>No bookmarks yet</h3>
          <p>Press Ctrl+B while reading to bookmark a page</p>
        </div>
      </div>
    );
  }

  return (
    <div className="bookmarks-view">
      <div className="bookmarks-header">
        <h2>Bookmarks ({allBookmarks.length})</h2>
      </div>
      <div>
        {allBookmarks.map((item) => (
          <div
            key={item.id}
            className="bookmark-item"
            onClick={() => handleOpenBookmark(item.comic_id, item.page_number)}
          >
            <span className="bookmark-icon">🔖</span>
            <div className="bookmark-info">
              <h4>{item.comic_title || `Comic #${item.comic_id}`}</h4>
              <p>Page {item.page_number}</p>
              {item.label && <span className="bookmark-label">{item.label}</span>}
            </div>
            <button
              className="bookmark-remove-btn"
              onClick={(e) => {
                e.stopPropagation();
                handleRemoveBookmark(item.id);
              }}
            >
              Remove
            </button>
          </div>
        ))}
      </div>
    </div>
  );
};

// ─── Search View ──────────────────────────────────────────────────────────

const SearchView: React.FC = () => {
  const [query, setQuery] = useState('');
  const [results, setResults] = useState<ComicDTO[]>([]);
  const [total, setTotal] = useState(0);
  const [isSearching, setIsSearching] = useState(false);
  const debounceRef = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  const { openComic } = useReaderStore();
  const { selectComic } = useLibraryStore();

  const doSearch = useCallback(async (q: string) => {
    if (!q.trim()) {
      setResults([]);
      setTotal(0);
      return;
    }

    setIsSearching(true);
    try {
      const { invoke } = await import('@tauri-apps/api/core');
      const result = await invoke<SearchResult>('search_comics', {
        request: { query: q, limit: 50, offset: 0 },
      });
      setResults(result.comics);
      setTotal(result.total);
    } catch (e) {
      console.error('Search failed:', e);
      setResults([]);
    }
    setIsSearching(false);
  }, []);

  const handleQueryChange = (value: string) => {
    setQuery(value);
    if (debounceRef.current) clearTimeout(debounceRef.current);
    debounceRef.current = setTimeout(() => doSearch(value), 300);
  };

  const handleOpenComic = async (comic: ComicDTO) => {
    selectComic(comic);
    openComic(comic);
  };

  return (
    <div className="search-view">
      <div className="search-header">
        <h2>Search</h2>
        <div className="search-input-wrapper">
          <span className="search-icon">🔍</span>
          <input
            type="text"
            className="search-input"
            placeholder="Search by title, author, genre..."
            value={query}
            onChange={(e) => handleQueryChange(e.target.value)}
            autoFocus
          />
        </div>
        {query && (
          <p className="search-results-info">
            Found {total} result{total !== 1 ? 's' : ''} for "{query}"
          </p>
        )}
      </div>

      {isSearching && (
        <div className="search-loading">
          <LoadingSpinner message="Searching..." />
        </div>
      )}

      {!isSearching && results.length > 0 && (
        <div className="comic-grid">
          {results.map((comic) => (
            <ComicCard
              key={comic.id}
              comic={comic}
              onClick={() => handleOpenComic(comic)}
            />
          ))}
        </div>
      )}

      {!isSearching && query && results.length === 0 && (
        <div className="empty-state">
          <span className="empty-icon">🔍</span>
          <h3>No results found</h3>
          <p>Try a different search term</p>
        </div>
      )}

      {!query && (
        <div className="empty-state">
          <span className="empty-icon">🔍</span>
          <h3>Search your library</h3>
          <p>Type to search by title, author, or genre</p>
        </div>
      )}
    </div>
  );
};

// ─── Settings View ────────────────────────────────────────────────────────

const SettingsView: React.FC = () => {
  const { settings, loadSettings, updateSetting } = useSettingsStore();

  useEffect(() => {
    loadSettings();
  }, []);

  return (
    <div className="bookmarks-view">
      <div className="bookmarks-header">
        <h2>Settings</h2>
      </div>
      <div style={{ display: 'flex', flexDirection: 'column', gap: 8 }}>
        {Object.entries(settings).map(([key, value]) => (
          <div
            key={key}
            style={{
              display: 'flex',
              justifyContent: 'space-between',
              alignItems: 'center',
              padding: 'var(--spacing-md)',
              background: 'var(--bg-card)',
              border: '1px solid var(--border-color)',
              borderRadius: 'var(--radius-md)',
            }}
          >
            <span style={{ fontSize: 14 }}>{key.replace(/_/g, ' ')}</span>
            <input
              style={{
                padding: '6px 10px',
                background: 'var(--bg-secondary)',
                border: '1px solid var(--border-color)',
                borderRadius: 'var(--radius-sm)',
                color: 'var(--text-primary)',
                fontSize: 13,
                maxWidth: 200,
              }}
              value={value}
              onChange={(e) => updateSetting(key, e.target.value)}
            />
          </div>
        ))}
      </div>
    </div>
  );
};

// ─── Status Bar ───────────────────────────────────────────────────────────

const StatusBar: React.FC<{ onAboutClick?: () => void }> = ({ onAboutClick }) => {
  const { comics } = useLibraryStore();

  const comicCount = comics.length;
  const favoriteCount = comics.filter(c => c.is_favorite).length;

  return (
    <div className="status-bar">
      <div className="status-bar-left">
        <span className="status-item">📚 {comicCount} comics</span>
        {favoriteCount > 0 && (
          <span className="status-item">★ {favoriteCount} favorites</span>
        )}
      </div>
      <div className="status-bar-right">
        <span
          className="status-item"
          onClick={onAboutClick}
          style={{ cursor: 'pointer', transition: 'color 0.15s ease' }}
          title="About Komik AI (Ctrl+I)"
          onMouseEnter={(e) => { e.currentTarget.style.color = 'var(--text-primary)'; }}
          onMouseLeave={(e) => { e.currentTarget.style.color = 'var(--text-muted)'; }}
        >
          Komik AI v1.0.0
        </span>
      </div>
    </div>
  );
};

// ─── Toast Container ──────────────────────────────────────────────────────

const ToastContainer: React.FC<{
  toasts: Toast[];
  onRemove: (id: number) => void;
}> = ({ toasts, onRemove }) => {
  useEffect(() => {
    if (toasts.length === 0) return;
    const timer = setTimeout(() => {
      onRemove(toasts[0].id);
    }, 3000);
    return () => clearTimeout(timer);
  }, [toasts, onRemove]);

  return (
    <div className="toast-container">
      {toasts.map((t) => (
        <div key={t.id} className={`toast toast-${t.type}`}>
          <span>{t.message}</span>
        </div>
      ))}
    </div>
  );
};

// ─── App ──────────────────────────────────────────────────────────────────

const App: React.FC = () => {
  const [activeView, setActiveView] = useState('library');
  const [showSplash, setShowSplash] = useState(true);
  const [showAbout, setShowAbout] = useState(false);
  const { loadSettings } = useSettingsStore();
  const { comic: readingComic } = useReaderStore();
  const [toasts, setToasts] = useState<Toast[]>([]);
  const { updateProgress } = useImportStore();

  // Wire up import:progress event from backend
  useImportProgress((progress) => {
    updateProgress(progress as any);
  });

  useEffect(() => {
    loadSettings();
  }, []);

  // Keyboard shortcut for About dialog
  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key === 'i') {
        e.preventDefault();
        setShowAbout(prev => !prev);
      }
    };
    window.addEventListener('keydown', handleKeyDown);
    return () => window.removeEventListener('keydown', handleKeyDown);
  }, []);

  const removeToast = (id: number) => {
    setToasts(prev => prev.filter(t => t.id !== id));
  };

  const renderView = () => {
    // If a comic is open in the reader, show ReaderView
    if (readingComic) {
      return <ReaderView />;
    }

    switch (activeView) {
      case 'library':
        return <LibraryBrowser setToasts={setToasts} />;
      case 'continue-reading':
        return <ContinueReadingView />;
      case 'bookmarks':
        return <BookmarksView />;
      case 'batch':
        return <BatchManager />;
      case 'search':
        return <SearchView />;
      case 'settings':
        return <SettingsView />;
      default:
        return <LibraryBrowser setToasts={setToasts} />;
    }
  };

  // Determine if we're in the reader for sidebar visibility
  const isReaderActive = !!readingComic;

  if (showSplash) {
    return <SplashScreen onFinish={() => setShowSplash(false)} />;
  }

  return (
    <ErrorBoundary>
      <div className="app-container">
        {!isReaderActive && <Sidebar activeView={activeView} onViewChange={setActiveView} />}
        <div style={{ display: 'flex', flexDirection: 'column', flex: 1, overflow: 'hidden' }}>
          <main className={isReaderActive ? 'main-content reader-active' : 'main-content'}>
            {renderView()}
          </main>
          {!isReaderActive && <StatusBar onAboutClick={() => setShowAbout(true)} />}
        </div>
        <ToastContainer toasts={toasts} onRemove={removeToast} />
        {showAbout && <AboutDialog onClose={() => setShowAbout(false)} />}
      </div>
    </ErrorBoundary>
  );
};

export default App;
