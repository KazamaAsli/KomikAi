import { create } from 'zustand';
import { invoke } from '@tauri-apps/api/core';
import type { SettingsMap } from '../types';

interface SettingsState {
  settings: SettingsMap;
  isLoading: boolean;

  loadSettings: () => Promise<void>;
  updateSetting: (key: string, value: string) => Promise<void>;
  getSetting: (key: string, defaultValue?: string) => string;
}

export const useSettingsStore = create<SettingsState>((set, get) => ({
  settings: {},
  isLoading: false,

  loadSettings: async () => {
    set({ isLoading: true });
    try {
      const settings = await invoke<SettingsMap>('get_settings');
      set({ settings, isLoading: false });
    } catch (e) {
      console.error('Failed to load settings:', e);
      set({ isLoading: false });
    }
  },

  updateSetting: async (key: string, value: string) => {
    try {
      await invoke<void>('update_setting', { key, value });
      set((state) => ({
        settings: { ...state.settings, [key]: value },
      }));
    } catch (e) {
      console.error('Failed to update setting:', e);
    }
  },

  getSetting: (key: string, defaultValue = '') => {
    return get().settings[key] ?? defaultValue;
  },
}));
