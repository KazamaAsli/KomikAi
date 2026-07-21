import { create } from 'zustand';
import { invoke } from '@tauri-apps/api/core';
import type { ComicDTO, PageMetaDTO, TranslatedRegionDTO } from '../types';

interface ReaderState {
  comic: ComicDTO | null;
  currentPage: number;
  pages: PageMetaDTO[];
  pageTranslations: Map<number, TranslatedRegionDTO[]>;
  isLoading: boolean;
  isProcessing: boolean;
  processingProgress: number;
  processingStatus: string;
  zoomMode: 'fit-width' | 'fit-height' | 'actual';
  displayMode: 'overlay' | 'side-panel' | 'dual';

  // Actions
  openComic: (comic: ComicDTO) => Promise<void>;
  navigateToPage: (page: number) => Promise<void>;
  nextPage: () => void;
  prevPage: () => void;
  setZoomMode: (mode: 'fit-width' | 'fit-height' | 'actual') => void;
  setDisplayMode: (mode: 'overlay' | 'side-panel' | 'dual') => void;
  closeReader: () => void;
  setProcessingStatus: (status: string, progress: number) => void;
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
  displayMode: 'overlay',

  openComic: async (comic: ComicDTO) => {
    set({ isLoading: true, comic, currentPage: (comic.last_read_page || 1) as number });
    try {
      const pages = await invoke<PageMetaDTO[]>('get_pages_metadata', {
        comicId: comic.id,
      });
      set({ pages, isLoading: false });
    } catch (e) {
      console.error('Failed to load pages:', e);
      set({ isLoading: false });
    }
  },

  navigateToPage: async (page: number) => {
    const { comic, pages } = get();
    if (!comic || page < 1 || page > pages.length) return;

    set({ currentPage: page, isProcessing: true });

    try {
      // Trigger page image loading
      await invoke<string>('get_page_image', {
        comicId: comic.id,
        pageNumber: page,
      });

      // Update reading progress
      await invoke<void>('update_reading_progress', {
        comicId: comic.id,
        pageNumber: page,
      }).catch(() => {}); // Non-critical, ignore errors
    } catch (e) {
      console.error('Failed to load page:', e);
    }

    set({ isProcessing: false });
  },

  nextPage: () => {
    const { currentPage, pages } = get();
    if (currentPage < pages.length) {
      get().navigateToPage(currentPage + 1);
    }
  },

  prevPage: () => {
    const { currentPage } = get();
    if (currentPage > 1) {
      get().navigateToPage(currentPage - 1);
    }
  },

  setZoomMode: (mode) => set({ zoomMode: mode }),
  setDisplayMode: (mode) => set({ displayMode: mode }),

  closeReader: () => {
    set({
      comic: null,
      currentPage: 0,
      pages: [],
      pageTranslations: new Map(),
      isLoading: false,
      isProcessing: false,
    });
  },

  setProcessingStatus: (status: string, progress: number) => {
    set({
      processingStatus: status,
      processingProgress: progress,
      isProcessing: status !== 'complete' && status !== '',
    });
  },
}));
