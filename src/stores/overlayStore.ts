import { create } from 'zustand';
import { invoke } from '@tauri-apps/api/core';

// ─── Types ────────────────────────────────────────────────────────────────

export interface OverlayRegionData {
  region_id: number;
  region_index: number;
  bubble_type: string;
  bbox_x: number;
  bbox_y: number;
  bbox_width: number;
  bbox_height: number;
  rotation: number;
  original_text: string;
  translated_text: string;
  ocr_confidence: number | null;
  translation_confidence: number | null;
  is_verified: boolean;
  layout: TextLayoutData | null;
}

export interface TextLayoutData {
  font_size: number;
  line_count: number;
  lines: string[];
  overflow: boolean;
  scale_factor: number;
  render_width: number;
  render_height: number;
}

export interface PageOverlayData {
  page_id: number;
  page_width: number;
  page_height: number;
  regions: OverlayRegionData[];
  display_mode: string;
}

export interface AggregatedOverlayData {
  page_overlay: PageOverlayData;
  debug_data: DebugOverlayData | null;
  render_stats: OverlayRenderStats;
}

export interface DebugOverlayData {
  regions: DebugOverlayInfo[];
  total_regions: number;
  total_bubbles: number;
  total_matched: number;
}

export interface DebugOverlayInfo {
  region_id: number;
  region_index: number;
  bubble_type: string;
  bbox_x: number;
  bbox_y: number;
  bbox_width: number;
  bbox_height: number;
  original_text: string;
  translated_text: string;
  ocr_confidence: number | null;
  translation_confidence: number | null;
  font_size: number;
  line_count: number;
  overflow: boolean;
  is_verified: boolean;
}

export interface OverlayRenderStats {
  total_regions: number;
  rendered_regions: number;
  layout_time_ms: number;
  total_processing_time_ms: number;
  cache_hit: boolean;
  memory_estimate_bytes: number;
}

export interface OverlayStyle {
  font: {
    font_family: string;
    fallback_font: string;
    font_size: number;
    font_weight: string;
    min_font_size: number;
    max_font_size: number;
  };
  text_color: { r: number; g: number; b: number; a: number };
  outline: { enabled: boolean; width: number; color: { r: number; g: number; b: number; a: number } };
  shadow: { enabled: boolean; offset_x: number; offset_y: number; blur: number; color: { r: number; g: number; b: number; a: number } };
  background: { enabled: boolean; color: { r: number; g: number; b: number; a: number }; border_radius: number; padding: number };
  opacity: number;
  line_height: number;
  letter_spacing: number;
}

export type DisplayMode = 'OverlayOnly' | 'SemiTransparent' | 'BackgroundBox' | 'Debug';

export interface OverlayConfig {
  display_mode: DisplayMode;
  enabled: boolean;
  opacity: number;
  show_original: boolean;
  auto_translate: boolean;
  line_height: number;
  letter_spacing: number;
  padding: number;
  max_scale_reduction: number;
}

// ─── Store ────────────────────────────────────────────────────────────────

interface OverlayState {
  overlayData: AggregatedOverlayData | null;
  config: OverlayConfig | null;
  style: OverlayStyle | null;
  isLoading: boolean;
  isEnabled: boolean;
  displayMode: DisplayMode;
  autoHide: boolean;
  showDebugPanel: boolean;

  // Actions
  loadOverlayData: (pageId: number, pageWidth: number, pageHeight: number) => Promise<void>;
  loadConfig: () => Promise<void>;
  loadStyle: () => Promise<void>;
  updateConfig: (config: Partial<OverlayConfig>) => Promise<void>;
  updateStyle: (style: Partial<OverlayStyle>) => Promise<void>;
  setDisplayMode: (mode: DisplayMode) => void;
  toggleOverlay: () => void;
  toggleAutoHide: () => void;
  toggleDebugPanel: () => void;
  clearOverlayData: () => void;
  clearCache: () => Promise<void>;
}

export const useOverlayStore = create<OverlayState>((set, get) => ({
  overlayData: null,
  config: null,
  style: null,
  isLoading: false,
  isEnabled: true,
  displayMode: 'SemiTransparent',
  autoHide: false,
  showDebugPanel: false,

  loadOverlayData: async (pageId: number, pageWidth: number, pageHeight: number) => {
    set({ isLoading: true });
    try {
      const data = await invoke<AggregatedOverlayData>('get_overlay_data', {
        pageId,
        pageWidth,
        pageHeight,
      });
      set({ overlayData: data, isLoading: false });
    } catch (e) {
      console.error('Failed to load overlay data:', e);
      set({ isLoading: false });
    }
  },

  loadConfig: async () => {
    try {
      const config = await invoke<OverlayConfig>('get_overlay_config');
      set({ config, displayMode: config.display_mode });
    } catch (e) {
      console.error('Failed to load overlay config:', e);
    }
  },

  loadStyle: async () => {
    try {
      const style = await invoke<OverlayStyle>('get_overlay_style');
      set({ style });
    } catch (e) {
      console.error('Failed to load overlay style:', e);
    }
  },

  updateConfig: async (partial: Partial<OverlayConfig>) => {
    const current = get().config;
    if (!current) return;
    const updated = { ...current, ...partial };
    try {
      await invoke<void>('update_overlay_config', { config: updated });
      set({ config: updated, displayMode: updated.display_mode });
    } catch (e) {
      console.error('Failed to update overlay config:', e);
    }
  },

  updateStyle: async (partial: Partial<OverlayStyle>) => {
    const current = get().style;
    if (!current) return;
    const updated = { ...current, ...partial };
    try {
      await invoke<void>('update_overlay_style', { style: updated });
      set({ style: updated });
    } catch (e) {
      console.error('Failed to update overlay style:', e);
    }
  },

  setDisplayMode: (mode: DisplayMode) => {
    get().updateConfig({ display_mode: mode });
    set({ displayMode: mode });
  },

  toggleOverlay: () => {
    const { isEnabled } = get();
    get().updateConfig({ enabled: !isEnabled });
    set({ isEnabled: !isEnabled });
  },

  toggleAutoHide: () => {
    set(state => ({ autoHide: !state.autoHide }));
  },

  toggleDebugPanel: () => {
    set(state => ({ showDebugPanel: !state.showDebugPanel }));
  },

  clearOverlayData: () => {
    set({ overlayData: null });
  },

  clearCache: async () => {
    try {
      await invoke<void>('clear_overlay_cache');
      console.log('Overlay cache cleared');
    } catch (e) {
      console.error('Failed to clear overlay cache:', e);
    }
  },
}));
