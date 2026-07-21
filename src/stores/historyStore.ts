import { create } from 'zustand';
import { invoke } from '@tauri-apps/api/core';
import type { HistoryDTO } from '../types';

interface HistoryState {
  recentHistory: HistoryDTO[];
  isLoading: boolean;

  loadRecentHistory: (limit?: number) => Promise<void>;
  updateProgress: (comicId: number, pageNumber: number) => Promise<void>;
}

export const useHistoryStore = create<HistoryState>((set) => ({
  recentHistory: [],
  isLoading: false,

  loadRecentHistory: async (limit = 20) => {
    set({ isLoading: true });
    try {
      const history = await invoke<HistoryDTO[]>('get_recent_history', { limit });
      set({ recentHistory: history, isLoading: false });
    } catch (e) {
      console.error('Failed to load history:', e);
      set({ isLoading: false });
    }
  },

  updateProgress: async (comicId: number, pageNumber: number) => {
    try {
      await invoke<void>('update_reading_progress', {
        comicId,
        pageNumber,
      });
    } catch (e) {
      console.error('Failed to update progress:', e);
    }
  },
}));
