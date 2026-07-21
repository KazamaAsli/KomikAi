import React, { useState, useEffect } from 'react';
import { convertFileSrc } from '@tauri-apps/api/core';
import { Sidebar } from './components/Layout/Sidebar';
import { ErrorBoundary } from './components/Common/ErrorBoundary';
import { LoadingSpinner } from './components/Common/LoadingSpinner';
import { useLibraryStore } from './stores/libraryStore';
import { useHistoryStore } from './stores/historyStore';
import { useSettingsStore } from './stores/settingsStore';
import { useReaderStore } from './stores/readerStore';
import './styles/variables.css';
import './App.css';

const LibraryView: React.FC = () => {
  const { comics, isLoading, loadComics, importComic, selectComic } = useLibraryStore();
  const { openComic } = useReaderStore();

  useEffect(() => {
    loadComics();
  }, []);

  const handleImportComic = async () => {
    try {
      const { open } = await import('@tauri-apps/plugin-dialog');
      const selected = await open({
        multiple: false,
        filters: [{
          name: 'Comics',
          extensions: ['cbz', 'cbr', 'pdf', 'zip'],
        }],
      });

      if (!selected) {
        const folderSelected = await open({
          multiple: false,
          directory: true,
        });
        if (folderSelected) {
          await importComic(folderSelected as string);
        }
      } else if (typeof selected === 'string') {
        await importComic(selected);
      }
    } catch (e) {
      console.error('Import failed:', e);
    }
  };

  if (isLoading) {
    return <LoadingSpinner message="Loading library..." />;
  }

  return (
    <div className="library-view">
      <div className="library-header">
        <h2>My Library</h2>
        <button className="btn-primary" onClick={handleImportComic}>
          + Import Comic
        </button>
      </div>

      {comics.length === 0 ? (
        <div className="empty-state">
          <span className="empty-icon">📚</span>
          <h3>No comics yet</h3>
          <p>Import your first comic to get started</p>
          <button className="btn-primary" onClick={handleImportComic}>
            Import Comic
          </button>
        </div>
      ) : (
        <div className="comic-grid">
          {comics.map((comic) => (
            <div
              key={comic.id}
              className="comic-card"
              onClick={() => {
                selectComic(comic);
                openComic(comic);
              }}
            >
              <div className="comic-cover">
                {comic.cover_thumb_path ? (
                  <img
                    src={convertFileSrc(comic.cover_thumb_path)}
                    alt={comic.title}
                  />
                ) : (
                  <div className="comic-cover-placeholder">
                    <span>📘</span>
                  </div>
                )}
              </div>
              <div className="comic-info">
                <h4 className="comic-title">{comic.title}</h4>
                <p className="comic-meta">
                  {comic.page_count} pages
                  {comic.series_title && ` \u00b7 ${comic.series_title}`}
                </p>
                {comic.last_read_page && (
                  <div className="progress-bar">
                    <div
                      className="progress-fill"
                      style={{
                        width: `${Math.round(
                          (comic.last_read_page / comic.page_count) * 100
                        )}%`,
                      }}
                    />
                  </div>
                )}
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  );
};

const ContinueReadingView: React.FC = () => {
  const { recentHistory, isLoading, loadRecentHistory } = useHistoryStore();
  const { openComic } = useReaderStore();
  const { getComic, selectComic } = useLibraryStore();

  useEffect(() => {
    loadRecentHistory();
  }, []);

  if (isLoading) return <LoadingSpinner message="Loading history..." />;

  if (recentHistory.length === 0) {
    return (
      <div className="empty-state">
        <span className="empty-icon">📖</span>
        <h3>No reading history</h3>
        <p>Start reading a comic to see your history here</p>
      </div>
    );
  }

  return (
    <div className="library-view">
      <div className="library-header">
        <h2>Continue Reading</h2>
      </div>
      <div className="history-list">
        {recentHistory.map((item) => (
          <div
            key={item.id}
            className="history-item"
            onClick={async () => {
              try {
                const comic = await getComic(item.comic_id);
                selectComic(comic);
                openComic(comic);
              } catch (e) {
                console.error('Failed to open comic:', e);
              }
            }}
          >
            <div className="history-info">
              <h4>{item.comic_title}</h4>
              <p>
                Page {item.last_page} of {item.total_pages}
                {item.completed ? ' \u00b7 Completed!' : ''}
              </p>
              <div className="progress-bar">
                <div
                  className="progress-fill"
                  style={{ width: `${item.progress_percent.toFixed(0)}%` }}
                />
              </div>
            </div>
            <span className="history-percent">
              {item.progress_percent.toFixed(0)}%
            </span>
          </div>
        ))}
      </div>
    </div>
  );
};

const PlaceholderView: React.FC<{ title: string; icon: string }> = ({
  title,
  icon,
}) => (
  <div className="empty-state">
    <span className="empty-icon">{icon}</span>
    <h3>{title}</h3>
    <p>Coming soon</p>
  </div>
);

const App: React.FC = () => {
  const [activeView, setActiveView] = useState('library');
  const { loadSettings } = useSettingsStore();

  useEffect(() => {
    loadSettings();
  }, []);

  const renderView = () => {
    switch (activeView) {
      case 'library':
        return <LibraryView />;
      case 'continue-reading':
        return <ContinueReadingView />;
      case 'bookmarks':
        return <PlaceholderView title="Bookmarks" icon="🔖" />;
      case 'search':
        return <PlaceholderView title="Search" icon="🔍" />;
      case 'settings':
        return <PlaceholderView title="Settings" icon="⚙️" />;
      default:
        return <LibraryView />;
    }
  };

  return (
    <ErrorBoundary>
      <div className="app-container">
        <Sidebar activeView={activeView} onViewChange={setActiveView} />
        <main className="main-content">
          {renderView()}
        </main>
      </div>
    </ErrorBoundary>
  );
};

export default App;
