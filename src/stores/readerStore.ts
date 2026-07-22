import { create } from 'zustand';
import { invoke } from '@tauri-apps/api/core';
import { convertFileSrc } from '@tauri-apps/api/core';
import type { ComicDTO, PageMetaDTO, TranslatedRegionDTO, Bookmark } from '../types';

// ─── Image Cache ──────────────────────────────────────────────────────────

const imageCache = new Map<string, string>();
const MAX_CACHE_SIZE = 80; // Increased for 2+2 prefetch

const MAX_DISK_CACHE_MB = 5120;

function trimInMemoryCache() {
  if (imageCache.size > MAX_CACHE_SIZE) {
    const entriesToDelete = imageCache.size - MAX_CACHE_SIZE;
    const keys = Array.from(imageCache.keys());
    for (let i = 0; i < entriesToDelete; i++) imageCache.delete(keys[i]);
  }
}

// ─── Types ────────────────────────────────────────────────────────────────

export type ReaderMode = 'single' | 'double' | 'scroll' | 'horizontal' | 'manga' | 'webtoon';
export type ZoomMode = 'fit-width' | 'fit-height' | 'fit-window' | 'actual';

export interface ReaderSettings {
  zoomMode: ZoomMode;
  readerMode: ReaderMode;
  scrollPosition?: number;
  windowWidth?: number;
  windowHeight?: number;
  bgColor?: string;
  animationSpeed?: number;
  uiScale?: number;
}

const READER_SETTINGS_KEY = 'reader_settings_v2';

// ─── Store ────────────────────────────────────────────────────────────────

interface ReaderState {
  comic: ComicDTO | null;
  currentPage: number;
  pages: PageMetaDTO[];
  pageTranslations: Map<number, TranslatedRegionDTO[]>;
  isLoading: boolean;
  isProcessing: boolean;
  processingProgress: number;
  processingStatus: string;
  zoomMode: ZoomMode;
  readerMode: ReaderMode;
  scrollMode: boolean;
  pageUrls: Map<number, string>;
  panPosition: { x: number; y: number };
  zoomScale: number;
  isFullscreen: boolean;
  showSidebar: boolean;
  showToolbar: boolean;
  readingStartTime: number | null;
  readingDuration: number;
  bookmarks: Bookmark[];
  memoryEstimate: string;

  // Actions
  openComic: (comic: ComicDTO) => Promise<void>;
  navigateToPage: (page: number) => Promise<void>;
  nextPage: () => void;
  prevPage: () => void;
  goToPage: (page: number) => void;
  setZoomMode: (mode: ZoomMode) => void;
  setReaderMode: (mode: ReaderMode) => void;
  setScrollMode: (enabled: boolean) => void;
  setPanPosition: (pos: { x: number; y: number }) => void;
  setZoomScale: (scale: number) => void;
  toggleFullscreen: () => void;
  setShowToolbar: (show: boolean) => void;
  toggleFocusMode: () => void;
  closeReader: () => void;
  setProcessingStatus: (status: string, progress: number) => void;
  preloadPage: (page: number) => Promise<void>;
  getPageUrl: (page: number) => Promise<string>;
  loadReaderSettings: () => Promise<void>;
  saveReaderSettings: () => Promise<void>;
  cleanupDiskCache: () => Promise<void>;
  addBookmarkCurrentPage: () => Promise<void>;
  removeBookmark: (bookmarkId: number) => Promise<void>;
  loadBookmarks: () => Promise<void>;
  goToBookmark: (page: number) => void;
  updateMemoryEstimate: () => void;
}

export const useReaderStore = create<ReaderState>((set, get) => ({
  comic: null,
  currentPage: 0,
  pages: [],
  pageTranslations: new Map(),
  isLoading: false,
  isProcessing: false,
  processingProgress: 0,
  processingStatus: '',
  zoomMode: 'fit-width',
  readerMode: 'single',
  scrollMode: false,
  pageUrls: new Map(),
  panPosition: { x: 0, y: 0 },
  zoomScale: 1,
  isFullscreen: false,
  showSidebar: true,
  showToolbar: true,
  readingStartTime: null,
  readingDuration: 0,
  bookmarks: [],
  memoryEstimate: '0 MB',

  openComic: async (comic: ComicDTO) => {
    set({
      isLoading: true,
      comic,
      currentPage: (comic.last_read_page || 1) as number,
      panPosition: { x: 0, y: 0 },
      zoomScale: 1,
      pageUrls: new Map(),
      readingStartTime: Date.now(),
      readingDuration: 0,
      isFullscreen: false,
      showToolbar: true,
    });

    await get().loadReaderSettings();
    await get().loadBookmarks();

    try {
      const pages = await invoke<PageMetaDTO[]>('get_pages_metadata', { comicId: comic.id });
      set({ pages, isLoading: false });

      // Prefetch: 2 before + current + 2 after = 5 pages
      const startPage = (comic.last_read_page || 1) as number;
      const prefetchPages = new Set([startPage]);
      for (let i = 1; i <= 2; i++) {
        if (startPage - i >= 1) prefetchPages.add(startPage - i);
        if (startPage + i <= pages.length) prefetchPages.add(startPage + i);
      }
      for (const p of prefetchPages) get().preloadPage(p);
    } catch (e) {
      console.error('Failed to load pages:', e);
      set({ isLoading: false });
    }
  },

  navigateToPage: async (page: number) => {
    const { comic, pages } = get();
    if (!comic || page < 1 || page > pages.length) return;

    const startTime = Date.now();
    set({ currentPage: page, isProcessing: true, panPosition: { x: 0, y: 0 }, zoomScale: 1 });

    try {
      await get().getPageUrl(page);
      await invoke<void>('update_reading_progress', { comicId: comic.id, pageNumber: page }).catch(() => {});

      // Prefetch: 2 before + current + 2 after
      const activePages = new Set([page]);
      for (let i = 1; i <= 2; i++) {
        if (page - i >= 1) { activePages.add(page - i); get().preloadPage(page - i); }
        if (page + i <= pages.length) { activePages.add(page + i); get().preloadPage(page + i); }
      }

      // Purge pages beyond 5 from memory
      set((state) => {
        const newUrls = new Map(state.pageUrls);
        for (const p of newUrls.keys()) {
          if (!activePages.has(p)) newUrls.delete(p);
        }
        return { pageUrls: newUrls };
      });

      // Track reading duration
      const rs = get().readingStartTime;
      if (rs) {
        const elapsed = Math.floor((Date.now() - rs) / 1000);
        set({ readingDuration: elapsed });
      }

      get().updateMemoryEstimate();

      // Benchmark: page change should be < 30ms
      const elapsed = Date.now() - startTime;
      if (elapsed > 50) console.debug(`Page change: ${elapsed}ms`);
    } catch (e) {
      console.error('Failed to load page:', e);
    }

    set({ isProcessing: false });
  },

  nextPage: () => {
    const { currentPage, pages, readerMode } = get();
    const increment = (readerMode === 'double' || readerMode === 'manga') ? 2 : 1;
    const next = readerMode === 'manga' ? currentPage - increment : currentPage + increment;
    if (next >= 1 && next <= pages.length) get().navigateToPage(next);
  },

  prevPage: () => {
    const { currentPage, readerMode } = get();
    const decrement = (readerMode === 'double' || readerMode === 'manga') ? 2 : 1;
    const prev = readerMode === 'manga' ? currentPage + decrement : currentPage - decrement;
    if (prev >= 1) get().navigateToPage(prev);
  },

  goToPage: (page: number) => get().navigateToPage(page),

  setZoomMode: (mode) => {
    set({ zoomMode: mode, panPosition: { x: 0, y: 0 }, zoomScale: 1 });
    get().saveReaderSettings();
  },

  setReaderMode: (mode: ReaderMode) => {
    const scrollMode = mode === 'scroll' || mode === 'horizontal' || mode === 'webtoon';
    set({ readerMode: mode, scrollMode });
    get().saveReaderSettings();
  },

  setScrollMode: (enabled: boolean) => {
    const mode: ReaderMode = enabled ? 'scroll' : 'single';
    set({ readerMode: mode, scrollMode: enabled });
    get().saveReaderSettings();
  },

  setPanPosition: (pos) => set({ panPosition: pos }),
  setZoomScale: (scale) => set({ zoomScale: Math.max(0.25, Math.min(8, scale)) }),

  toggleFullscreen: () => {
    if (document.fullscreenElement) {
      document.exitFullscreen();
      set({ isFullscreen: false });
    } else {
      document.documentElement.requestFullscreen();
      set({ isFullscreen: true });
    }
  },

  setShowToolbar: (show) => set({ showToolbar: show }),

  toggleFocusMode: () => {
    const { showToolbar } = get();
    if (showToolbar) {
      set({ showToolbar: false, showSidebar: false, zoomMode: 'fit-height' });
    } else {
      set({ showToolbar: true, showSidebar: true });
    }
  },

  closeReader: () => {
    const state = get();
    state.saveReaderSettings();
    set({
      comic: null, currentPage: 0, pages: [], pageTranslations: new Map(),
      pageUrls: new Map(), isLoading: false, isProcessing: false,
      readerMode: 'single', scrollMode: false, zoomMode: 'fit-width',
      panPosition: { x: 0, y: 0 }, zoomScale: 1,
      isFullscreen: false, showToolbar: true, readingStartTime: null, readingDuration: 0,
      bookmarks: [], memoryEstimate: '0 MB',
    });
    imageCache.clear();
    state.cleanupDiskCache();
  },

  setProcessingStatus: (status: string, progress: number) => {
    set({ processingStatus: status, processingProgress: progress, isProcessing: status !== 'complete' && status !== '' });
  },

  preloadPage: async (page: number) => {
    const { pageUrls } = get();
    if (pageUrls.has(page)) return;
    get().getPageUrl(page).catch(() => {});
  },

  getPageUrl: async (page: number): Promise<string> => {
    const { comic, currentPage } = get();
    if (!comic) throw new Error('No comic opened');
    const cacheKey = `${comic.id}:${page}`;
    if (imageCache.has(cacheKey)) return imageCache.get(cacheKey)!;

    const filePath = await invoke<string>('get_page_image', { comicId: comic.id, pageNumber: page });
    const url = convertFileSrc(filePath);
    imageCache.set(cacheKey, url);
    trimInMemoryCache();

    const isActive = Math.abs(page - currentPage) <= 2;
    if (isActive) {
      set(state => ({ pageUrls: new Map(state.pageUrls).set(page, url) }));
    }
    return url;
  },

  loadReaderSettings: async () => {
    try {
      const str = localStorage.getItem(READER_SETTINGS_KEY);
      if (str) {
        const s: ReaderSettings = JSON.parse(str);
        set({
          zoomMode: s.zoomMode || 'fit-width',
          readerMode: s.readerMode || 'single',
          scrollMode: s.readerMode === 'scroll' || s.readerMode === 'horizontal' || s.readerMode === 'webtoon',
        });
      }
    } catch {}
  },

  saveReaderSettings: async () => {
    try {
      const { zoomMode, readerMode } = get();
      localStorage.setItem(READER_SETTINGS_KEY, JSON.stringify({
        zoomMode, readerMode, windowWidth: window.innerWidth, windowHeight: window.innerHeight,
      }));
    } catch {}
  },

  cleanupDiskCache: async () => {
    try { await invoke<void>('cleanup_cache', { maxSizeMb: MAX_DISK_CACHE_MB }); } catch {}
  },

  addBookmarkCurrentPage: async () => {
    const { comic, currentPage } = get();
    if (!comic) return;
    try {
      const bookmark = await invoke<Bookmark>('add_bookmark', {
        create: { comic_id: comic.id, page_number: currentPage, label: null },
      });
      set(state => ({ bookmarks: [...state.bookmarks, bookmark as any] }));
    } catch (e) { console.error('Failed to add bookmark:', e); }
  },

  removeBookmark: async (bookmarkId: number) => {
    try {
      await invoke<void>('remove_bookmark', { bookmarkId });
      set(state => ({ bookmarks: state.bookmarks.filter(b => b.id !== bookmarkId) }));
    } catch (e) { console.error('Failed to remove bookmark:', e); }
  },

  loadBookmarks: async () => {
    const { comic } = get();
    if (!comic) return;
    try {
      const bookmarks = await invoke<Bookmark[]>('get_bookmarks', { comicId: comic.id });
      set({ bookmarks });
    } catch {}
  },

  goToBookmark: (page: number) => get().navigateToPage(page),

  updateMemoryEstimate: () => {
    const { pageUrls } = get();
    const count = pageUrls.size;
    const est = count * 3; // ~3MB per high-res image
    set({ memoryEstimate: `${est} MB` });
  },
}));
