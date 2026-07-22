import { create } from 'zustand';
import { invoke } from '@tauri-apps/api/core';
import type { ComicDTO, Series, SeriesCreate } from '../types';

interface LibraryState {
  comics: ComicDTO[];
  series: Series[];
  selectedComic: ComicDTO | null;
  isLoading: boolean;
  error: string | null;
  favoritesOnly: boolean;

  // Actions
  loadComics: (seriesId?: number, sort?: string, favoritesOnly?: boolean) => Promise<void>;
  loadSeries: () => Promise<void>;
  getComic: (id: number) => Promise<ComicDTO>;
  importComic: (path: string, seriesId?: number) => Promise<ComicDTO>;
  scanFolder: (path: string) => Promise<ComicDTO[]>;
  rescanFolder: (path: string) => Promise<ComicDTO[]>;
  toggleFavorite: (comicId: number) => Promise<boolean>;
  deleteComic: (id: number) => Promise<void>;
  createSeries: (create: SeriesCreate) => Promise<Series>;
  selectComic: (comic: ComicDTO | null) => void;
  setFavoritesOnly: (value: boolean) => void;
  clearError: () => void;
}

export const useLibraryStore = create<LibraryState>((set, get) => ({
  comics: [],
  series: [],
  selectedComic: null,
  isLoading: false,
  error: null,
  favoritesOnly: false,

  loadComics: async (seriesId?: number, sort?: string, favoritesOnly?: boolean) => {
    set({ isLoading: true, error: null });
    try {
      const favFilter = favoritesOnly ?? get().favoritesOnly;
      const comics = await invoke<ComicDTO[]>('list_comics', {
        seriesId: seriesId ?? null,
        sort: sort ?? null,
        favoritesOnly: favFilter || null,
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

  scanFolder: async (path: string) => {
    set({ isLoading: true, error: null });
    try {
      const comics = await invoke<ComicDTO[]>('scan_library_folder', {
        path,
      });
      // Refresh comics list
      await get().loadComics();
      set({ isLoading: false });
      return comics;
    } catch (e) {
      set({ error: String(e), isLoading: false });
      throw e;
    }
  },

  rescanFolder: async (path: string) => {
    set({ isLoading: true, error: null });
    try {
      const comics = await invoke<ComicDTO[]>('rescan_library_folder', {
        path,
      });
      await get().loadComics();
      set({ isLoading: false });
      return comics;
    } catch (e) {
      set({ error: String(e), isLoading: false });
      throw e;
    }
  },

  toggleFavorite: async (comicId: number) => {
    try {
      const newStatus = await invoke<boolean>('toggle_favorite', { comicId });
      // Update local state
      set((state) => ({
        comics: state.comics.map((c) =>
          c.id === comicId ? { ...c, is_favorite: newStatus } : c
        ),
      }));
      return newStatus;
    } catch (e) {
      console.error('Failed to toggle favorite:', e);
      return false;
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

  setFavoritesOnly: (value: boolean) => {
    set({ favoritesOnly: value });
  },

  clearError: () => set({ error: null }),
}));
