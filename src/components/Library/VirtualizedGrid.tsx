import React, { useState, useRef, useEffect, useCallback, useMemo } from 'react';
import { convertFileSrc } from '@tauri-apps/api/core';
import type { ComicDTO } from '../../types';

const CARD_WIDTH = 180;
const CARD_GAP = 16;
const OVERSCAN = 4; // cards to render above/below viewport

interface VirtualizedGridProps {
  comics: ComicDTO[];
  selectedIds: Set<number>;
  onSelect: (id: number, multi?: boolean, range?: boolean) => void;
  onOpen: (comic: ComicDTO) => void;
  onFavorite?: (id: number) => void;
  onContextMenu: (e: React.MouseEvent, comic: ComicDTO) => void;
  itemCount?: number;
}

export const VirtualizedGrid: React.FC<VirtualizedGridProps> = ({
  comics,
  selectedIds,
  onSelect,
  onOpen,
  onFavorite: _onFavorite,
  onContextMenu,
}) => {
  const containerRef = useRef<HTMLDivElement>(null);
  const [scrollTop, setScrollTop] = useState(0);
  const [containerWidth, setContainerWidth] = useState(800);

  // Calculate columns based on container width
  const columns = useMemo(() => {
    const colWidth = CARD_WIDTH + CARD_GAP;
    return Math.max(1, Math.floor(containerWidth / colWidth));
  }, [containerWidth]);

  const totalRows = useMemo(() => {
    return Math.ceil(comics.length / columns);
  }, [comics.length, columns]);

  const rowHeight = CARD_WIDTH * 1.4 + CARD_GAP + 80; // aspect ratio + info + gap

  // Visible range
  const visibleRange = useMemo(() => {
    const startRow = Math.max(0, Math.floor(scrollTop / rowHeight) - OVERSCAN);
    const endRow = Math.min(totalRows, Math.ceil((scrollTop + window.innerHeight) / rowHeight) + OVERSCAN);
    return { startRow, endRow };
  }, [scrollTop, totalRows, rowHeight]);

  // Visible comics
  const visibleComics = useMemo(() => {
    const result: Array<{ comic: ComicDTO; index: number; col: number; row: number }> = [];
    for (let row = visibleRange.startRow; row < visibleRange.endRow; row++) {
      for (let col = 0; col < columns; col++) {
        const index = row * columns + col;
        if (index >= comics.length) break;
        result.push({
          comic: comics[index],
          index,
          col,
          row,
        });
      }
    }
    return result;
  }, [comics, visibleRange, columns]);

  // Track container width on resize
  useEffect(() => {
    const container = containerRef.current;
    if (!container) return;

    const observer = new ResizeObserver((entries) => {
      for (const entry of entries) {
        setContainerWidth(entry.contentRect.width);
      }
    });
    observer.observe(container);
    setContainerWidth(container.clientWidth);

    return () => observer.disconnect();
  }, []);

  const handleScroll = useCallback(() => {
    if (containerRef.current) {
      setScrollTop(containerRef.current.scrollTop);
    }
  }, []);

  const totalHeight = totalRows * rowHeight;

  return (
    <div
      ref={containerRef}
      className="virtualized-grid"
      onScroll={handleScroll}
    >
      <div style={{ height: totalHeight, position: 'relative' }}>
        {visibleComics.map(({ comic, col, row }) => {
          const isSelected = selectedIds.has(comic.id);
          const progress = comic.last_read_page && comic.page_count > 0
            ? Math.round((comic.last_read_page / comic.page_count) * 100)
            : 0;

          return (
            <div
              key={comic.id}
              className={`grid-card ${isSelected ? 'grid-card-selected' : ''}`}
              style={{
                position: 'absolute',
                top: row * rowHeight,
                left: col * (CARD_WIDTH + CARD_GAP),
                width: CARD_WIDTH,
              }}
              onClick={(e) => {
                if (e.ctrlKey || e.metaKey) {
                  onSelect(comic.id, true);
                } else if (e.shiftKey) {
                  onSelect(comic.id, false, true);
                } else {
                  onSelect(comic.id);
                  onOpen(comic);
                }
              }}
              onContextMenu={(e) => onContextMenu(e, comic)}
            >
              {/* Cover */}
              <div className="grid-card-cover">
                {comic.cover_thumb_path ? (
                  <img
                    src={convertFileSrc(comic.cover_thumb_path)}
                    alt={comic.title}
                    loading="lazy"
                  />
                ) : (
                  <div className="comic-cover-placeholder" style={{ fontSize: 40 }}>
                    📘
                  </div>
                )}

                {/* Badges */}
                <div className="grid-card-badges">
                  {comic.is_favorite && <span className="badge badge-fav">★</span>}
                  {comic.language && <span className="badge badge-lang">{comic.language}</span>}
                  {comic.file_format && <span className="badge badge-format">{comic.file_format}</span>}
                </div>

                {/* Reading progress bar on cover */}
                {progress > 0 && (
                  <div className="grid-card-progress">
                    <div className="grid-card-progress-fill" style={{ width: `${progress}%` }} />
                  </div>
                )}

                {/* Selection checkbox */}
                {isSelected && <div className="grid-card-check">✓</div>}
              </div>

              {/* Info */}
              <div className="grid-card-info">
                <h4 className="grid-card-title">{comic.title}</h4>
                <p className="grid-card-meta">
                  {comic.series_title && <span>{comic.series_title}</span>}
                  {comic.volume && <span> · Vol.{comic.volume}</span>}
                  {comic.chapter && <span> · Ch.{comic.chapter}</span>}
                </p>
                <p className="grid-card-sub">
                  {comic.page_count} pages
                  {progress > 0 && ` · ${progress}%`}
                  {comic.author && ` · ${comic.author}`}
                </p>
              </div>
            </div>
          );
        })}
      </div>
    </div>
  );
};
