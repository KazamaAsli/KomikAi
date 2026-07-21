import { create } from 'zustand';
import { invoke } from '@tauri-apps/api/core';
import type { ComicDTO, Series, SeriesCreate } from '../types';

interface LibraryState {
  comics: ComicDTO[];
  series: Series[];
  selectedComic: ComicDTO | null;
  isLoading: boolean;
  error: string | null;

  // Actions
  loadComics: (seriesId?: number, sort?: string) => Promise<void>;
  loadSeries: () => Promise<void>;
  getComic: (id: number) => Promise<ComicDTO>;
  importComic: (path: string, seriesId?: number) => Promise<ComicDTO>;
  deleteComic: (id: number) => Promise<void>;
  createSeries: (create: SeriesCreate) => Promise<Series>;
  selectComic: (comic: ComicDTO | null) => void;
  clearError: () => void;
}

export const useLibraryStore = create<LibraryState>((set, get) => ({
  comics: [],
  series: [],
  selectedComic: null,
  isLoading: false,
  error: null,

  loadComics: async (seriesId?: number, sort?: string) => {
    set({ isLoading: true, error: null });
    try {
      const comics = await invoke<ComicDTO[]>('list_comics', {
        seriesId: seriesId ?? null,
        sort: sort ?? null,
      });
      set({ comics, isLoading: false });
    } catch (e) {
      set({ error: String(e), isLoading: false });
    }
  },

  loadSeries: async () => {
    try {
      const series = await invoke<Series[]>('list_series');
      set({ series });
    } catch (e) {
      set({ error: String(e) });
    }
  },

  getComic: async (id: number) => {
    return await invoke<ComicDTO>('get_comic', { id });
  },

  importComic: async (path: string, seriesId?: number) => {
    set({ isLoading: true, error: null });
    try {
      const comic = await invoke<ComicDTO>('import_comic', {
        path,
        seriesId: seriesId ?? null,
      });
      // Refresh comics list
      await get().loadComics();
      set({ isLoading: false });
      return comic;
    } catch (e) {
      set({ error: String(e), isLoading: false });
      throw e;
    }
  },

  deleteComic: async (id: number) => {
    try {
      await invoke<void>('delete_comic', { id });
      await get().loadComics();
    } catch (e) {
      set({ error: String(e) });
    }
  },

  createSeries: async (create: SeriesCreate) => {
    const series = await invoke<Series>('create_series', { create });
    await get().loadSeries();
    return series;
  },

  selectComic: (comic: ComicDTO | null) => {
    set({ selectedComic: comic });
  },

  clearError: () => set({ error: null }),
}));
