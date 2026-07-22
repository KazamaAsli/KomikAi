import { create } from 'zustand';
import { invoke } from '@tauri-apps/api/core';
import type { BookmarkDTO, BookmarkCreate, Bookmark } from '../types';

interface BookmarkState {
  bookmarks: BookmarkDTO[];
  allBookmarks: BookmarkDTO[];
  isLoading: boolean;

  loadBookmarks: (comicId: number) => Promise<void>;
  loadAllBookmarks: () => Promise<void>;
  addBookmark: (create: BookmarkCreate) => Promise<Bookmark>;
  removeBookmark: (bookmarkId: number) => Promise<void>;
}

export const useBookmarkStore = create<BookmarkState>((set) => ({
  bookmarks: [],
  allBookmarks: [],
  isLoading: false,

  loadBookmarks: async (comicId: number) => {
    set({ isLoading: true });
    try {
      const bookmarks = await invoke<BookmarkDTO[]>('get_bookmarks', { comicId });
      set({ bookmarks, isLoading: false });
    } catch (e) {
      console.error('Failed to load bookmarks:', e);
      set({ isLoading: false });
    }
  },

  loadAllBookmarks: async () => {
    set({ isLoading: true });
    try {
      const bookmarks = await invoke<BookmarkDTO[]>('get_all_bookmarks');
      set({ allBookmarks: bookmarks, isLoading: false });
    } catch (e) {
      console.error('Failed to load all bookmarks:', e);
      set({ isLoading: false });
    }
  },

  addBookmark: async (create: BookmarkCreate) => {
    const bookmark = await invoke<Bookmark>('add_bookmark', { create });
    return bookmark;
  },

  removeBookmark: async (bookmarkId: number) => {
    await invoke<void>('remove_bookmark', { bookmarkId });
    set((state) => ({
      bookmarks: state.bookmarks.filter((b) => b.id !== bookmarkId),
      allBookmarks: state.allBookmarks.filter((b) => b.id !== bookmarkId),
    }));
  },
}));
