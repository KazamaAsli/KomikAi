import React, { useEffect, useState } from 'react';
import { useSettingsStore } from '../../stores/settingsStore';
import { LoadingSpinner } from '../Common/LoadingSpinner';

type ThemeMode = 'dark' | 'light' | 'system';

export const SettingsView: React.FC = () => {
  const { settings, isLoading, loadSettings, updateSetting } = useSettingsStore();
  const [apiKey, setApiKey] = useState('');
  const [apiUrl, setApiUrl] = useState('');
  const [model, setModel] = useState('');
  const [theme, setTheme] = useState<ThemeMode>('dark');
  const [statusMsg, setStatusMsg] = useState<{ type: 'success' | 'error'; text: string } | null>(null);

  useEffect(() => {
    loadSettings();
  }, []);

  useEffect(() => {
    if (settings['api_key']) setApiKey(settings['api_key']);
    if (settings['api_url'] || !apiUrl) setApiUrl(settings['api_url'] || 'https://api.openai.com/v1');
    if (settings['model'] || !model) setModel(settings['model'] || 'gpt-4o-mini');
    if (settings['theme']) setTheme(settings['theme'] as ThemeMode);
  }, [settings]);

  const showStatus = (type: 'success' | 'error', text: string) => {
    setStatusMsg({ type, text });
    setTimeout(() => setStatusMsg(null), 3000);
  };

  const handleSaveApiKey = async () => {
    try {
      await updateSetting('api_key', apiKey);
      await updateSetting('api_url', apiUrl);
      await updateSetting('model', model);
      showStatus('success', 'API configuration saved');
    } catch {
      showStatus('error', 'Failed to save API configuration');
    }
  };

  const handleThemeChange = async (newTheme: ThemeMode) => {
    setTheme(newTheme);
    try {
      await updateSetting('theme', newTheme);
      document.documentElement.setAttribute('data-theme', newTheme === 'system' ? 
        (window.matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light') : newTheme);
      showStatus('success', `Theme changed to ${newTheme}`);
    } catch {
      showStatus('error', 'Failed to change theme');
    }
  };

  const handleClearCache = async () => {
    try {
      const { invoke } = await import('@tauri-apps/api/core');
      await invoke('cleanup_cache', { maxSizeMb: 5120 });
      showStatus('success', 'Cache cleared successfully');
    } catch {
      showStatus('error', 'Failed to clear cache');
    }
  };

  const handleResetSettings = async () => {
    if (!window.confirm('Reset all settings to defaults? This cannot be undone.')) return;
    try {
      // Reset key settings to defaults
      await updateSetting('api_key', '');
      await updateSetting('api_url', 'https://api.openai.com/v1');
      await updateSetting('model', 'gpt-4o-mini');
      await updateSetting('theme', 'dark');
      setApiKey('');
      setApiUrl('https://api.openai.com/v1');
      setModel('gpt-4o-mini');
      setTheme('dark');
      document.documentElement.setAttribute('data-theme', 'dark');
      showStatus('success', 'Settings reset to defaults');
    } catch {
      showStatus('error', 'Failed to reset settings');
    }
  };

  if (isLoading) return <LoadingSpinner message="Loading settings..." />;

  return (
    <div className="settings-view">
      <div className="settings-header">
        <h2>Settings</h2>
      </div>

      {statusMsg && (
        <div className={`settings-toast settings-toast-${statusMsg.type}`}>
          {statusMsg.text}
        </div>
      )}

      <div className="settings-content">

        {/* ── Theme Section ── */}
        <section className="settings-section">
          <h3>Theme</h3>
          <p className="settings-desc">Choose your preferred appearance</p>
          <div className="theme-options">
            <button
              className={`theme-option ${theme === 'dark' ? 'theme-option-active' : ''}`}
              onClick={() => handleThemeChange('dark')}
            >
              <span className="theme-icon">🌙</span>
              <span>Dark</span>
            </button>
            <button
              className={`theme-option ${theme === 'light' ? 'theme-option-active' : ''}`}
              onClick={() => handleThemeChange('light')}
            >
              <span className="theme-icon">☀️</span>
              <span>Light</span>
            </button>
            <button
              className={`theme-option ${theme === 'system' ? 'theme-option-active' : ''}`}
              onClick={() => handleThemeChange('system')}
            >
              <span className="theme-icon">💻</span>
              <span>System</span>
            </button>
          </div>
        </section>

        {/* ── Translation Provider ── */}
        <section className="settings-section">
          <h3>AI Translation Provider</h3>
          <p className="settings-desc">
            Configure your OpenAI-compatible API key for translation features.
            Currently using <strong>Mock Provider</strong> — translations will be simulated until an API key is configured.
          </p>
          <div className="settings-field">
            <label>API Key</label>
            <input
              type="password"
              className="settings-input"
              placeholder="sk-..."
              value={apiKey}
              onChange={(e) => setApiKey(e.target.value)}
            />
          </div>
          <div className="settings-field">
            <label>API URL</label>
            <input
              type="text"
              className="settings-input"
              placeholder="https://api.openai.com/v1"
              value={apiUrl}
              onChange={(e) => setApiUrl(e.target.value)}
            />
          </div>
          <div className="settings-field">
            <label>Model</label>
            <input
              type="text"
              className="settings-input"
              placeholder="gpt-4o-mini"
              value={model}
              onChange={(e) => setModel(e.target.value)}
            />
          </div>
          <button className="btn-primary settings-save-btn" onClick={handleSaveApiKey}>
            Save API Configuration
          </button>
          {!apiKey && (
            <div className="settings-notice">
              ⚠️ No API key configured. Translation will use mock data.
              Set your API key above for real translations.
            </div>
          )}
        </section>

        {/* ── Cache Section ── */}
        <section className="settings-section">
          <h3>Cache Management</h3>
          <p className="settings-desc">Manage local caches to free up disk space</p>
          <div className="settings-actions">
            <button className="btn-primary settings-action-btn" onClick={handleClearCache}>
              🗑 Clear All Cache
            </button>
          </div>
        </section>

        {/* ── About Section ── */}
        <section className="settings-section">
          <h3>About</h3>
          <div className="about-info">
            <div className="about-row">
              <span className="about-label">Application</span>
              <span className="about-value">Komik AI Desktop</span>
            </div>
            <div className="about-row">
              <span className="about-label">Version</span>
              <span className="about-value">1.0.0</span>
            </div>
            <div className="about-row">
              <span className="about-label">Engine</span>
              <span className="about-value">Tauri 2 + React 19</span>
            </div>
            <div className="about-row">
              <span className="about-label">License</span>
              <span className="about-value">MIT</span>
            </div>
            <div className="about-row">
              <span className="about-label">Repository</span>
              <span className="about-value">
                <a
                  href="#"
                  onClick={(e) => e.preventDefault()}
                  style={{ color: 'var(--brand-primary)', textDecoration: 'none' }}
                  title="github.com/KazamaAsli/KomikAi"
                >
                  github.com/KazamaAsli/KomikAi
                </a>
              </span>
            </div>
          </div>
        </section>

        {/* ── Reset Section ── */}
        <section className="settings-section settings-section-danger">
          <h3>Reset</h3>
          <p className="settings-desc">Reset all settings to their default values</p>
          <button className="btn-danger settings-action-btn" onClick={handleResetSettings}>
            ⚠ Reset All Settings
          </button>
        </section>
      </div>
    </div>
  );
};
