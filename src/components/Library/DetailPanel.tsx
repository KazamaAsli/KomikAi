import React from 'react';
import { convertFileSrc } from '@tauri-apps/api/core';
import type { ComicDTO } from '../../types';

interface DetailPanelProps {
  comic: ComicDTO | null;
  openFolder: (path: string) => void;
  toggleFavorite: (id: number) => void;
  rebuildThumbnail: (id: number) => void;
  onClose: () => void;
}

function formatSize(bytes: number | null): string {
  if (bytes == null) return 'Unknown';
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

function formatDate(dateStr: string | null): string {
  if (!dateStr) return 'Unknown';
  try {
    const d = new Date(dateStr);
    return d.toLocaleDateString(undefined, { year: 'numeric', month: 'short', day: 'numeric' });
  } catch {
    return dateStr;
  }
}

export const DetailPanel: React.FC<DetailPanelProps> = ({
  comic,
  openFolder,
  toggleFavorite,
  rebuildThumbnail,
  onClose,
}) => {
  if (!comic) return null;

  const progress = comic.last_read_page && comic.page_count > 0
    ? Math.round((comic.last_read_page / comic.page_count) * 100)
    : 0;

  return (
    <div className="detail-panel-overlay" onClick={onClose}>
      <div className="detail-panel" onClick={(e) => e.stopPropagation()}>
        <button className="detail-panel-close" onClick={onClose}>✕</button>

        {/* Large Thumbnail */}
        <div className="detail-panel-thumb">
          {comic.cover_thumb_path ? (
            <img src={convertFileSrc(comic.cover_thumb_path)} alt={comic.title} />
          ) : (
            <div className="comic-cover-placeholder" style={{ fontSize: 80 }}>
              📘
            </div>
          )}
          {comic.is_favorite && <span className="detail-fav-badge">★</span>}
        </div>

        {/* Title & Metadata */}
        <div className="detail-panel-info">
          <h2 className="detail-title">{comic.title}</h2>

          {comic.series_title && (
            <div className="detail-field">
              <span className="detail-label">Series</span>
              <span className="detail-value">{comic.series_title}</span>
            </div>
          )}
          {comic.author && (
            <div className="detail-field">
              <span className="detail-label">Author</span>
              <span className="detail-value">{comic.author}</span>
            </div>
          )}
          {comic.volume && (
            <div className="detail-field">
              <span className="detail-label">Volume</span>
              <span className="detail-value">{comic.volume}</span>
            </div>
          )}
          {comic.chapter && (
            <div className="detail-field">
              <span className="detail-label">Chapter</span>
              <span className="detail-value">{comic.chapter}</span>
            </div>
          )}
          <div className="detail-field">
            <span className="detail-label">Pages</span>
            <span className="detail-value">{comic.page_count}</span>
          </div>
          <div className="detail-field">
            <span className="detail-label">Format</span>
            <span className="detail-value">{comic.file_format.toUpperCase()}</span>
          </div>
          <div className="detail-field">
            <span className="detail-label">Size</span>
            <span className="detail-value">{formatSize(comic.file_size)}</span>
          </div>
          {comic.language && (
            <div className="detail-field">
              <span className="detail-label">Language</span>
              <span className="detail-value">{comic.language.toUpperCase()}</span>
            </div>
          )}
          {comic.file_hash && (
            <div className="detail-field">
              <span className="detail-label">Hash</span>
              <span className="detail-value detail-hash">{comic.file_hash.substring(0, 16)}...</span>
            </div>
          )}
          <div className="detail-field">
            <span className="detail-label">Location</span>
            <span className="detail-value detail-path" title={comic.file_path}>
              {comic.file_path.split(/[/\\]/).slice(-3).join('/')}
            </span>
          </div>
          <div className="detail-field">
            <span className="detail-label">Imported</span>
            <span className="detail-value">{formatDate(comic.added_at)}</span>
          </div>
          <div className="detail-field">
            <span className="detail-label">Updated</span>
            <span className="detail-value">{formatDate(comic.updated_at)}</span>
          </div>

          {/* Reading Progress */}
          {comic.last_read_page != null && comic.last_read_page > 0 && (
            <div className="detail-progress-section">
              <div className="detail-field">
                <span className="detail-label">Progress</span>
                <span className="detail-value">{progress}% (Page {comic.last_read_page})</span>
              </div>
              <div className="progress-bar">
                <div className="progress-fill" style={{ width: `${progress}%` }} />
              </div>
            </div>
          )}
        </div>

        {/* Action Buttons */}
        <div className="detail-panel-actions">
          <button
            className={`detail-btn ${comic.is_favorite ? 'detail-btn-fav-active' : ''}`}
            onClick={() => toggleFavorite(comic.id)}
          >
            {comic.is_favorite ? '★ Favorited' : '☆ Add to Favorites'}
          </button>
          <button className="detail-btn" onClick={() => openFolder(comic.file_path)}>
            📁 Open Folder
          </button>
          <button className="detail-btn" onClick={() => rebuildThumbnail(comic.id)}>
            🖼 Rebuild Thumbnail
          </button>
        </div>
      </div>
    </div>
  );
};
