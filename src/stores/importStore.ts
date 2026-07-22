import { create } from 'zustand';
import { invoke } from '@tauri-apps/api/core';
import type { ComicDTO, DetailedImportProgress, ImportHistoryDTO } from '../types';

interface ImportState {
  isImporting: boolean;
  progress: DetailedImportProgress | null;
  showImportDialog: boolean;
  importHistory: ImportHistoryDTO[];
  importType: 'folder' | 'cbz' | null;

  // Actions
  importFolder: (path: string) => Promise<ComicDTO[]>;
  importCbz: (path: string) => Promise<ComicDTO[]>;
  cancelImport: () => Promise<void>;
  loadImportHistory: () => Promise<void>;
  setShowImportDialog: (show: boolean) => void;
  updateProgress: (progress: DetailedImportProgress) => void;
  resetProgress: () => void;
}

export const useImportStore = create<ImportState>((set) => ({
  isImporting: false,
  progress: null,
  showImportDialog: false,
  importHistory: [],
  importType: null,

  importFolder: async (path: string) => {
    set({ isImporting: true, showImportDialog: true, importType: 'folder' });
    try {
      const result = await invoke<ComicDTO[]>('batch_import_folder', { path, seriesId: null });
      set({ isImporting: false, importType: null });
      return result;
    } catch (e) {
      set({ isImporting: false, importType: null });
      throw e;
    }
  },

  importCbz: async (path: string) => {
    set({ isImporting: true, showImportDialog: true, importType: 'cbz' });
    try {
      const result = await invoke<ComicDTO[]>('batch_import_cbz', { path, seriesId: null });
      set({ isImporting: false, importType: null });
      return result;
    } catch (e) {
      set({ isImporting: false, importType: null });
      throw e;
    }
  },

  cancelImport: async () => {
    try {
      await invoke<void>('cancel_import');
      set({ isImporting: false });
    } catch (e) {
      console.error('Failed to cancel import:', e);
    }
  },

  loadImportHistory: async () => {
    try {
      const history = await invoke<ImportHistoryDTO[]>('get_import_history', { limit: 20 });
      set({ importHistory: history });
    } catch (e) {
      console.error('Failed to load import history:', e);
    }
  },

  setShowImportDialog: (show: boolean) => {
    set({ showImportDialog: show });
  },

  updateProgress: (progress: DetailedImportProgress) => {
    set({ progress, isImporting: progress.status !== 'Complete' && progress.status !== 'Cancelled' && typeof progress.status !== 'object' });
  },

  resetProgress: () => {
    set({ progress: null, isImporting: false, importType: null });
  },
}));
