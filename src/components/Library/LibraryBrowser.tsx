import React, { useState, useEffect, useCallback, useMemo } from 'react';
import { convertFileSrc } from '@tauri-apps/api/core';
import { useLibraryStore } from '../../stores/libraryStore';
import { useReaderStore } from '../../stores/readerStore';
import { useHistoryStore } from '../../stores/historyStore';
import { useImportStore } from '../../stores/importStore';
import type { ComicDTO, HistoryDTO } from '../../types';
import { VirtualizedGrid } from './VirtualizedGrid';
import { ContextMenu, type ContextMenuItem } from './ContextMenu';
import { DetailPanel } from './DetailPanel';
import { LoadingSpinner } from '../Common/LoadingSpinner';

interface LibraryBrowserProps {
  setToasts: React.Dispatch<React.SetStateAction<Array<{ id: number; message: string; type: 'success' | 'error' | 'info' }>>>;
}

let toastIdCounter = 0;

// ─── Onboarding ───────────────────────────────────────────────────────────

const OnboardingState: React.FC<{
  onImportCbz: () => void;
  onImportFolder: () => void;
  onScanFolder: () => void;
}> = ({ onImportCbz, onImportFolder, onScanFolder }) => (
  <div className="onboarding">
    <div className="onboarding-content">
      <span className="onboarding-icon">📚</span>
      <h2>Welcome to Komik AI</h2>
      <p>Your comic reading companion. Import your first comic to get started.</p>
      <div className="onboarding-actions">
        <button className="btn-primary" onClick={onImportCbz}>📦 Import CBZ</button>
        <button className="btn-primary" onClick={onImportFolder}>📁 Import Folder</button>
        <button className="btn-primary scan-folder-btn" onClick={onScanFolder}>🔍 Scan Folder</button>
      </div>
      <div className="onboarding-tips">
        <h3>Tips</h3>
        <ul>
          <li>📦 Import CBZ/ZIP archives directly</li>
          <li>📁 Import a folder of images as a single comic</li>
          <li>🔍 Scan a folder to automatically find all comics</li>
          <li>★ Mark favorites to quickly find your best comics</li>
        </ul>
      </div>
    </div>
  </div>
);

// ─── Recent Row Item ──────────────────────────────────────────────────────

const RecentRowItem: React.FC<{ item: HistoryDTO; onClick: () => void }> = ({ item, onClick }) => {
  const coverUrl = item.comic_cover ? convertFileSrc(item.comic_cover) : null;
  return (
    <div className="recent-card" onClick={onClick}>
      <div className="recent-card-cover">
        {coverUrl ? (
          <img src={coverUrl} alt={item.comic_title} loading="lazy" />
        ) : (
          <div className="comic-cover-placeholder" style={{ fontSize: 32 }}>📖</div>
        )}
        <div className="recent-progress-overlay">
          <div className="recent-progress-fill" style={{ width: `${Math.min(item.progress_percent, 100)}%` }} />
        </div>
      </div>
      <div className="recent-card-info">
        <h4>{item.comic_title}</h4>
        <span>{item.progress_percent.toFixed(0)}% · Page {item.last_page}</span>
      </div>
    </div>
  );
};

// ─── Filter State ────────────────────────────────────────────────────────

interface Filters {
  favoritesOnly: boolean;
  unreadOnly: boolean;
  finishedOnly: boolean;
  language: string | null;
  fileFormat: string | null;
  searchQuery: string;
}

type SortKey = 'title' | 'recent' | 'added' | 'progress' | 'file_size' | 'page_count';

// ─── Main Library Browser ────────────────────────────────────────────────

export const LibraryBrowser: React.FC<LibraryBrowserProps> = ({ setToasts }) => {
  const {
    comics,
    isLoading,
    loadComics,
    deleteComic,
    toggleFavorite,
    selectComic,
  } = useLibraryStore();
  const { openComic } = useReaderStore();
  const { recentHistory, loadRecentHistory } = useHistoryStore();
  const { importCbz, importFolder } = useImportStore();

  // ─── State ─────────────────────────────────────────────────────────────

  const [sort, setSort] = useState<SortKey>('title');
  const [filters, setFilters] = useState<Filters>({
    favoritesOnly: false,
    unreadOnly: false,
    finishedOnly: false,
    language: null,
    fileFormat: null,
    searchQuery: '',
  });
  const [selectedIds, setSelectedIds] = useState<Set<number>>(new Set());
  const [lastSelectedComicId, setLastSelectedComicId] = useState<number>(-1);
  const [contextMenu, setContextMenu] = useState<{ x: number; y: number; comic: ComicDTO } | null>(null);
  const [detailComic, setDetailComic] = useState<ComicDTO | null>(null);
  const [showDetail, setShowDetail] = useState(false);
  const [confirmDelete, setConfirmDelete] = useState<ComicDTO | null>(null);
  const [confirmBatchDelete, setConfirmBatchDelete] = useState(false);

  // ─── Data Loading ─────────────────────────────────────────────────────

  useEffect(() => {
    const sortMapping: Record<string, string> = {
      title: 'title',
      recent: 'recent',
      added: 'added',
      progress: 'recent',
      file_size: 'title',
      page_count: 'title',
    };
    loadComics(undefined, sortMapping[sort] || 'title', filters.favoritesOnly || undefined);
  }, [sort, filters.favoritesOnly]);

  useEffect(() => {
    loadRecentHistory(5);
  }, []);

  // ─── Filtered & Sorted Comics ─────────────────────────────────────────

  const filteredComics = useMemo(() => {
    let result = [...comics];
    if (filters.searchQuery) {
      const q = filters.searchQuery.toLowerCase();
      result = result.filter(c =>
        c.title.toLowerCase().includes(q) ||
        (c.series_title && c.series_title.toLowerCase().includes(q)) ||
        (c.author && c.author.toLowerCase().includes(q)) ||
        (c.genre && c.genre.toLowerCase().includes(q)) ||
        c.file_path.toLowerCase().includes(q)
      );
    }
    if (filters.unreadOnly) result = result.filter(c => c.last_read_page == null || c.last_read_page === 0);
    if (filters.finishedOnly) result = result.filter(c => c.last_read_page != null && c.last_read_page >= c.page_count);
    if (filters.language) result = result.filter(c => c.language === filters.language);
    if (filters.fileFormat) result = result.filter(c => c.file_format === filters.fileFormat);
    switch (sort) {
      case 'title': result.sort((a, b) => a.title.localeCompare(b.title)); break;
      case 'recent': result.sort((a, b) => new Date(b.updated_at).getTime() - new Date(a.updated_at).getTime()); break;
      case 'added': result.sort((a, b) => new Date(b.added_at).getTime() - new Date(a.added_at).getTime()); break;
      case 'progress': {
        const p = (c: ComicDTO) => c.last_read_page && c.page_count > 0 ? c.last_read_page / c.page_count : 0;
        result.sort((a, b) => p(b) - p(a)); break;
      }
      case 'file_size': result.sort((a, b) => (b.file_size || 0) - (a.file_size || 0)); break;
      case 'page_count': result.sort((a, b) => b.page_count - a.page_count); break;
    }
    return result;
  }, [comics, filters, sort]);

  // ─── Selection Handling ──────────────────────────────────────────────

  const handleSelect = useCallback((id: number, multi = false, range = false) => {
    setSelectedIds((prev) => {
      const next = new Set(prev);
      if (range && lastSelectedComicId >= 0) {
        // Find indices of both IDs in the current filtered list
        const ids = filteredComics.map(c => c.id);
        const startIdx = ids.indexOf(lastSelectedComicId);
        const endIdx = ids.indexOf(id);
        if (startIdx >= 0 && endIdx >= 0) {
          const from = Math.min(startIdx, endIdx);
          const to = Math.max(startIdx, endIdx);
          for (let i = from; i <= to; i++) next.add(ids[i]);
        } else {
          next.add(id);
        }
      } else if (multi) {
        if (next.has(id)) next.delete(id);
        else next.add(id);
      } else {
        next.clear();
        next.add(id);
      }
      return next;
    });
    setLastSelectedComicId(id);
  }, [filteredComics, lastSelectedComicId]);

  // ─── Context Menu ────────────────────────────────────────────────────

  const handleContextMenu = useCallback((e: React.MouseEvent, comic: ComicDTO) => {
    e.preventDefault();
    setContextMenu({ x: e.clientX, y: e.clientY, comic });
  }, []);

  const getContextMenuItems = useCallback((): ContextMenuItem[] => {
    if (!contextMenu) return [];
    const comic = contextMenu.comic;
    const isSelected = selectedIds.has(comic.id);
    return [
      { id: 'open', label: 'Open', icon: '📖', onClick: () => handleOpenComic(comic) },
      { id: 'open-folder', label: 'Open Folder', icon: '📁', onClick: () => openInExplorer(comic.file_path) },
      { id: 'show-detail', label: 'Details', icon: 'ℹ️', onClick: () => { setDetailComic(comic); setShowDetail(true); } },
      { id: 'sep1', label: '', icon: '', separator: true, onClick: () => {} },
      { id: 'favorite', label: comic.is_favorite ? '★ Remove Favorite' : '☆ Add to Favorites', icon: '', onClick: () => toggleFavorite(comic.id) },
      { id: 'refresh-meta', label: 'Refresh Metadata', icon: '🔄', disabled: true, onClick: () => {} },
      { id: 'rebuild-thumb', label: 'Rebuild Thumbnail', icon: '🖼', disabled: true, onClick: () => {} },
      { id: 'sep2', label: '', icon: '', separator: true, onClick: () => {} },
      { id: 'remove', label: isSelected ? 'Remove Selected' : 'Remove from Library', icon: '🗑', danger: true, onClick: () => setConfirmDelete(comic) },
    ];
  }, [contextMenu, selectedIds]);

  // ─── Actions ─────────────────────────────────────────────────────────

  const handleOpenComic = useCallback((comic: ComicDTO) => {
    selectComic(comic);
    openComic(comic);
  }, [selectComic, openComic]);

  const openInExplorer = async (path: string) => {
    try {
      // Use Tauri shell's open API via invoke
      const { invoke } = await import('@tauri-apps/api/core');
      await invoke('plugin:shell|open', { path });
    } catch {
      // Try using the open command directly as fallback
      try {
        const { invoke } = await import('@tauri-apps/api/core');
        await invoke('open_folder', { path: path.split(/[/\\]/).slice(0, -1).join('/') || path });
      } catch {
        setToasts(prev => [...prev, { id: ++toastIdCounter, message: 'Cannot open folder in this environment', type: 'info' }]);
      }
    }
  };

  const handleFavorite = async (id: number) => {
    await toggleFavorite(id);
    setToasts(prev => [...prev, { id: ++toastIdCounter, message: 'Favorite updated', type: 'success' }]);
  };

  const handleDelete = async (comic: ComicDTO) => {
    try {
      await deleteComic(comic.id);
      setConfirmDelete(null);
      setSelectedIds(prev => { const n = new Set(prev); n.delete(comic.id); return n; });
      setToasts(prev => [...prev, { id: ++toastIdCounter, message: `Deleted "${comic.title}"`, type: 'success' }]);
    } catch (e) {
      setToasts(prev => [...prev, { id: ++toastIdCounter, message: 'Delete failed: ' + String(e), type: 'error' }]);
    }
  };

  const handleBatchDelete = async () => {
    try {
      const ids = [...selectedIds];
      for (const id of ids) await deleteComic(id);
      setConfirmBatchDelete(false);
      setSelectedIds(new Set());
      setToasts(prev => [...prev, { id: ++toastIdCounter, message: `Deleted ${ids.length} comic(s)`, type: 'success' }]);
    } catch (e) {
      setToasts(prev => [...prev, { id: ++toastIdCounter, message: 'Batch delete failed: ' + String(e), type: 'error' }]);
    }
  };

  const handleBatchFavorite = async () => {
    try {
      // Set all selected comics to favorited
      for (const id of selectedIds) {
        const comic = comics.find(c => c.id === id);
        if (comic && !comic.is_favorite) {
          await toggleFavorite(id);
        }
      }
      setToasts(prev => [...prev, { id: ++toastIdCounter, message: `Favorited ${selectedIds.size} comic(s)`, type: 'success' }]);
    } catch (e) {
      setToasts(prev => [...prev, { id: ++toastIdCounter, message: 'Batch favorite failed', type: 'error' }]);
    }
  };

  const handleSelectAll = () => {
    if (selectedIds.size === filteredComics.length) {
      setSelectedIds(new Set());
    } else {
      setSelectedIds(new Set(filteredComics.map(c => c.id)));
    }
  };

  const handleClearSelection = () => {
    setSelectedIds(new Set());
    setLastSelectedComicId(-1);
  };

  // ─── Import Handlers ────────────────────────────────────────────────

  const handleImportCbz = async () => {
    try {
      const { open } = await import('@tauri-apps/plugin-dialog');
      const selected = await open({ multiple: false, filters: [{ name: 'Comics', extensions: ['cbz', 'cbr', 'pdf', 'zip'] }] });
      if (selected && typeof selected === 'string') {
        await importCbz(selected);
        await loadComics();
        setToasts(prev => [...prev, { id: ++toastIdCounter, message: 'CBZ imported successfully!', type: 'success' }]);
      }
    } catch (e) {
      setToasts(prev => [...prev, { id: ++toastIdCounter, message: 'CBZ import failed: ' + String(e), type: 'error' }]);
    }
  };

  const handleImportFolder = async () => {
    try {
      const { open } = await import('@tauri-apps/plugin-dialog');
      const selected = await open({ multiple: false, directory: true });
      if (selected && typeof selected === 'string') {
        await importFolder(selected);
        await loadComics();
        setToasts(prev => [...prev, { id: ++toastIdCounter, message: 'Folder imported successfully!', type: 'success' }]);
      }
    } catch (e) {
      setToasts(prev => [...prev, { id: ++toastIdCounter, message: 'Import failed: ' + String(e), type: 'error' }]);
    }
  };

  const handleScanFolder = async () => {
    try {
      const { open } = await import('@tauri-apps/plugin-dialog');
      const selected = await open({ multiple: false, directory: true });
      if (selected) {
        const { scanFolder } = useLibraryStore.getState();
        const result = await scanFolder(selected as string);
        setToasts(prev => [...prev, { id: ++toastIdCounter, message: `Found ${result.length} comic(s)`, type: 'success' }]);
      }
    } catch (e) {
      setToasts(prev => [...prev, { id: ++toastIdCounter, message: 'Scan failed: ' + String(e), type: 'error' }]);
    }
  };

  const handleRecentClick = async (item: HistoryDTO) => {
    try {
      const comic = await useLibraryStore.getState().getComic(item.comic_id);
      handleOpenComic(comic);
    } catch { console.error('Failed to open comic from history'); }
  };

  // Reset selection when comics list changes
  useEffect(() => { setSelectedIds(new Set()); }, [comics.length]);

  // ─── Render ─────────────────────────────────────────────────────────

  // NOTE: useMemo MUST be called before any early return (Rules of Hooks)
  const languages = useMemo(() => [...new Set(comics.map(c => c.language).filter(Boolean))], [comics]) as string[];
  const fileFormats = useMemo(() => [...new Set(comics.map(c => c.file_format))], [comics]);

  if (isLoading && comics.length === 0) return <LoadingSpinner message="Loading library..." />;

  const hasComics = comics.length > 0;
  const hasFiltered = filteredComics.length > 0;
  const hasSelection = selectedIds.size > 0;
  const hasRecent = recentHistory.length > 0;

  // Onboarding when library is completely empty
  if (!hasComics) {
    return (
      <div className="library-browser">
        <OnboardingState onImportCbz={handleImportCbz} onImportFolder={handleImportFolder} onScanFolder={handleScanFolder} />
      </div>
    );
  }

  return (
    <div className="library-browser">
      {/* ─── Toolbar ──────────────────────────────────────── */}
      <div className="browser-toolbar">
        <div className="browser-toolbar-left">
          <h2>Library</h2>
          <span className="browser-count">{filteredComics.length} comic{filteredComics.length !== 1 ? 's' : ''}</span>
        </div>
        <div className="browser-toolbar-right">
          <button className="btn-primary" onClick={handleImportCbz}>📦 Import CBZ</button>
          <button className="btn-primary" onClick={handleImportFolder}>📁 Import Folder</button>
          <button className="btn-primary scan-folder-btn" onClick={handleScanFolder}>🔍 Scan</button>

          {hasSelection && (
            <div className="selection-actions">
              <span className="selection-count">{selectedIds.size} selected</span>
              <button className="filter-btn" onClick={handleClearSelection} title="Clear selection">✕</button>
              <button className="filter-btn" onClick={handleBatchFavorite} title="Favorite all selected">★ All</button>
              <button className="filter-btn filter-btn-active" onClick={() => setConfirmBatchDelete(true)} title="Delete selected">🗑 Del</button>
            </div>
          )}
        </div>
      </div>

      {/* ─── Search & Filter Bar ──────────────────────────── */}
      <div className="browser-filter-bar">
        <div className="browser-search-wrapper">
          <span className="browser-search-icon">🔍</span>
          <input
            type="text"
            className="browser-search-input"
            placeholder="Search by title, series, author, folder..."
            value={filters.searchQuery}
            onChange={(e) => setFilters(prev => ({ ...prev, searchQuery: e.target.value }))}
          />
          {filters.searchQuery && (
            <button className="browser-search-clear" onClick={() => setFilters(prev => ({ ...prev, searchQuery: '' }))}>✕</button>
          )}
        </div>
        <div className="browser-filters">
          <button className={`filter-btn ${filters.favoritesOnly ? 'filter-btn-active' : ''}`}
            onClick={() => setFilters(prev => ({ ...prev, favoritesOnly: !prev.favoritesOnly }))} title="Favorites">
            ★ Fav
          </button>
          <button className={`filter-btn ${filters.unreadOnly ? 'filter-btn-active' : ''}`}
            onClick={() => setFilters(prev => ({ ...prev, unreadOnly: !prev.unreadOnly, finishedOnly: false }))} title="Unread">
            📄 Unread
          </button>
          <button className={`filter-btn ${filters.finishedOnly ? 'filter-btn-active' : ''}`}
            onClick={() => setFilters(prev => ({ ...prev, finishedOnly: !prev.finishedOnly, unreadOnly: false }))} title="Finished">
            ✅ Finished
          </button>

          {languages.length > 1 && (
            <select className="sort-select" value={filters.language || ''}
              onChange={(e) => setFilters(prev => ({ ...prev, language: e.target.value || null }))}>
              <option value="">All Languages</option>
              {languages.map(l => <option key={l} value={l}>{l.toUpperCase()}</option>)}
            </select>
          )}
          {fileFormats.length > 1 && (
            <select className="sort-select" value={filters.fileFormat || ''}
              onChange={(e) => setFilters(prev => ({ ...prev, fileFormat: e.target.value || null }))}>
              <option value="">All Formats</option>
              {fileFormats.map(f => <option key={f} value={f}>{f.toUpperCase()}</option>)}
            </select>
          )}

          <select className="sort-select" value={sort} onChange={(e) => setSort(e.target.value as SortKey)}>
            <option value="title">Title</option>
            <option value="recent">Last Opened</option>
            <option value="added">Date Added</option>
            <option value="progress">Progress</option>
            <option value="file_size">File Size</option>
            <option value="page_count">Page Count</option>
          </select>

          <button className="filter-btn" onClick={handleSelectAll} title={selectedIds.size === filteredComics.length ? 'Deselect All' : 'Select All'}>
            {selectedIds.size === filteredComics.length ? '☐ None' : '☐ All'}
          </button>
        </div>
      </div>

      {/* ─── Continue Reading ─────────────────────────────── */}
      {hasRecent && !filters.favoritesOnly && !filters.searchQuery && (
        <div className="recent-section">
          <h3>📖 Continue Reading</h3>
          <div className="recent-horizontal">
            {recentHistory.map((item) => (
              <RecentRowItem key={`${item.comic_id}-${item.last_read_at}`} item={item} onClick={() => handleRecentClick(item)} />
            ))}
          </div>
        </div>
      )}

      {/* ─── Grid ──────────────────────────────────────────── */}
      {!hasFiltered && filters.searchQuery ? (
        <div className="empty-state">
          <span className="empty-icon">🔍</span>
          <h3>No results found</h3>
          <p>Try a different search term or adjust filters</p>
        </div>
      ) : (
        <div className="browser-grid-section">
          <VirtualizedGrid
            comics={filteredComics}
            selectedIds={selectedIds}
            onSelect={handleSelect}
            onOpen={handleOpenComic}
            onFavorite={handleFavorite}
            onContextMenu={handleContextMenu}
          />
        </div>
      )}

      {/* ─── Context Menu ─────────────────────────────────── */}
      {contextMenu && (
        <ContextMenu x={contextMenu.x} y={contextMenu.y} items={getContextMenuItems()} onClose={() => setContextMenu(null)} />
      )}

      {/* ─── Detail Panel ──────────────────────────────────── */}
      {showDetail && detailComic && (
        <DetailPanel comic={detailComic} openFolder={openInExplorer} toggleFavorite={handleFavorite} rebuildThumbnail={() => {}} onClose={() => setShowDetail(false)} />
      )}

      {/* ─── Delete Confirmations ─────────────────────────── */}
      {confirmDelete && (
        <div className="confirm-overlay" onClick={() => setConfirmDelete(null)}>
          <div className="confirm-dialog" onClick={(e) => e.stopPropagation()}>
            <h3>Delete Comic</h3>
            <p>Remove "{confirmDelete.title}" from the library? The original file will not be deleted.</p>
            <div className="confirm-actions">
              <button className="reader-btn" onClick={() => setConfirmDelete(null)}>Cancel</button>
              <button className="btn-danger" onClick={() => handleDelete(confirmDelete)}>Delete</button>
            </div>
          </div>
        </div>
      )}

      {confirmBatchDelete && (
        <div className="confirm-overlay" onClick={() => setConfirmBatchDelete(false)}>
          <div className="confirm-dialog" onClick={(e) => e.stopPropagation()}>
            <h3>Delete {selectedIds.size} Comic{selectedIds.size !== 1 ? 's' : ''}</h3>
            <p>Remove {selectedIds.size} comic{selectedIds.size !== 1 ? 's' : ''} from the library? Original files will not be deleted.</p>
            <div className="confirm-actions">
              <button className="reader-btn" onClick={() => setConfirmBatchDelete(false)}>Cancel</button>
              <button className="btn-danger" onClick={handleBatchDelete}>Delete All</button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
};
