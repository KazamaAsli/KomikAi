import React, { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { useSettingsStore } from '../../stores/settingsStore';

interface OcrBackendInfo {
  name: string;
  version: string;
  available: boolean;
  supported_languages: string[];
  description: string;
}

/**
 * MockBackendIndicator — shows a warning badge in the Reader toolbar
 * when OCR or Translation is using mock/simulated data.
 * 
 * - Translation: mock when no API key is configured
 * - OCR: dynamically queries backend status via Tauri command
 */
export const MockBackendIndicator: React.FC = () => {
  const { settings, loadSettings } = useSettingsStore();
  const [showTooltip, setShowTooltip] = useState(false);
  const [ocrInfo, setOcrInfo] = useState<OcrBackendInfo | null>(null);
  const [isLoadingInfo, setIsLoadingInfo] = useState(true);

  useEffect(() => {
    loadSettings();
    // Query real OCR backend info from Rust backend
    const fetchOcrBackend = async () => {
      setIsLoadingInfo(true);
      try {
        const info = await invoke<OcrBackendInfo>('get_ocr_backend_info');
        setOcrInfo(info);
      } catch (e) {
        console.error('Failed to get OCR backend info:', e);
      } finally {
        setIsLoadingInfo(false);
      }
    };
    fetchOcrBackend();
  }, []);

  // Don't render anything while loading to avoid brief "Mock" flicker
  if (isLoadingInfo) return null;

  const hasApiKey = !!settings['api_key'];
  const isTranslationMock = !hasApiKey;
  const isOcrMock = !ocrInfo?.available;
  const ocrName = ocrInfo?.name || 'Unknown';

  if (!isTranslationMock && !isOcrMock) return null;

  return (
    <div
      className="mock-indicator"
      onMouseEnter={() => setShowTooltip(true)}
      onMouseLeave={() => setShowTooltip(false)}
      onClick={() => setShowTooltip(!showTooltip)}
      style={{
        position: 'relative',
        display: 'inline-flex',
        alignItems: 'center',
        gap: 4,
        padding: '2px 8px',
        background: 'rgba(245, 158, 11, 0.15)',
        border: '1px solid rgba(245, 158, 11, 0.3)',
        borderRadius: 'var(--radius-sm, 4px)',
        cursor: 'pointer',
        fontSize: 10,
        fontWeight: 600,
        color: '#F59E0B',
        letterSpacing: '0.3px',
        whiteSpace: 'nowrap',
        userSelect: 'none',
      }}
    >
      <span>⚠️ MOCK</span>
      
      {showTooltip && (
        <div
          style={{
            position: 'absolute',
            top: '100%',
            right: 0,
            marginTop: 6,
            background: '#1E293B',
            border: '1px solid rgba(245, 158, 11, 0.2)',
            borderRadius: 'var(--radius-md, 8px)',
            padding: '10px 14px',
            minWidth: 260,
            zIndex: 1000,
            boxShadow: '0 8px 24px rgba(0,0,0,0.4)',
            fontSize: 11,
            lineHeight: 1.5,
            color: '#CBD5E1',
            whiteSpace: 'normal',
            textAlign: 'left',
            fontWeight: 400,
          }}
        >
          <div style={{ fontWeight: 600, color: '#F59E0B', marginBottom: 6, fontSize: 12 }}>
            ⚙️ Backend Status
          </div>
          
          <div style={{ marginBottom: 4, display: 'flex', justifyContent: 'space-between', gap: 12 }}>
            <span>OCR ({ocrName}):</span>
            <span style={{ color: isOcrMock ? '#F59E0B' : '#22C55E', fontWeight: 600 }}>
              {isOcrMock ? '⚠️ Mock' : '✅ Live'}
            </span>
          </div>
          
          <div style={{ marginBottom: 8, display: 'flex', justifyContent: 'space-between', gap: 12 }}>
            <span>Translation:</span>
            <span style={{ color: isTranslationMock ? '#F59E0B' : '#22C55E', fontWeight: 600 }}>
              {isTranslationMock ? '⚠️ Mock (No API Key)' : '✅ Live'}
            </span>
          </div>

          {isOcrMock && (
            <div style={{ fontSize: 10, color: '#64748B', borderTop: '1px solid rgba(255,255,255,0.06)', paddingTop: 6, marginTop: 4 }}>
              Tesseract OCR is not available. Install Tesseract 5.x from
              {' '}<a href="https://github.com/UB-Mannheim/tesseract/wiki" target="_blank" rel="noreferrer" style={{ color: '#60A5FA' }}>UB-Mannheim</a>
              {' '}and set your <code style={{ color: '#94A3B8' }}>TESSDATA_PREFIX</code> environment variable.
              Currently using simulated OCR output.
            </div>
          )}
          {isTranslationMock && (
            <div style={{ fontSize: 10, color: '#64748B', borderTop: '1px solid rgba(255,255,255,0.06)', paddingTop: 6 }}>
              Configure API Key in Settings for real translations.
            </div>
          )}
        </div>
      )}
    </div>
  );
};
