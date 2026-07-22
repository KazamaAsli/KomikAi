import React, { useState, useRef, useEffect, useCallback, useMemo } from 'react';
import { TranslationOverlay } from './TranslationOverlay';
import { useOverlayStore } from '../../stores/overlayStore';

interface PageViewProps {
  pageUrl: string | null;
  pageNumber: number;
  pageId: number;
  totalPages: number;
  zoomMode: 'fit-width' | 'fit-height' | 'fit-window' | 'actual';
  isActive: boolean;
  panPosition?: { x: number; y: number };
  zoomScale?: number;
  onLoad?: () => void;
  processedImageUrl?: string | null;
}

export const PageView: React.FC<PageViewProps> = ({
  pageUrl,
  pageNumber,
  pageId,
  totalPages,
  zoomMode,
  isActive,
  panPosition = { x: 0, y: 0 },
  zoomScale = 1,
  onLoad,
  processedImageUrl,
}) => {
  const [loaded, setLoaded] = useState(false);
  const [error, setError] = useState(false);
  const [entering, setEntering] = useState(true);
  const [imageNaturalSize, setImageNaturalSize] = useState<{ width: number; height: number } | null>(null);
  const imgRef = useRef<HTMLImageElement>(null);
  const containerRef = useRef<HTMLDivElement>(null);

  // Reset state when page changes
  useEffect(() => {
    setLoaded(false);
    setError(false);
    setEntering(true);
    // Entrance animation
    const timer = setTimeout(() => setEntering(false), 350);
    return () => clearTimeout(timer);
  }, [pageNumber, pageUrl]);

  // Load overlay data when page loads
  useEffect(() => {
    if (loaded && imageNaturalSize && pageId > 0) {
      useOverlayStore.getState().loadOverlayData(pageId, imageNaturalSize.width, imageNaturalSize.height);
    }
  }, [pageId, loaded, pageUrl]);

  const handleLoad = useCallback(() => {
    setLoaded(true);
    setEntering(false);
    // Capture natural image dimensions for overlay positioning
    if (imgRef.current) {
      setImageNaturalSize({
        width: imgRef.current.naturalWidth,
        height: imgRef.current.naturalHeight,
      });
    }
    onLoad?.();
  }, [onLoad]);

  const handleError = useCallback(() => {
    setError(true);
    setEntering(false);
  }, []);

  // Get image style based on zoom mode and pan/zoom
  const imageStyle = useMemo((): React.CSSProperties => {
    const base: React.CSSProperties = {
      display: 'block',
      transition: 'transform 0.2s cubic-bezier(0.25, 0.1, 0.25, 1), opacity 0.3s ease',
      userSelect: 'none',
      WebkitUserSelect: 'none',
      opacity: loaded ? 1 : 0,
    };

    switch (zoomMode) {
      case 'fit-width':
        return {
          ...base,
          width: '100%',
          height: 'auto',
          maxHeight: '100%',
          objectFit: 'contain',
        };
      case 'fit-height':
        return {
          ...base,
          height: '100%',
          width: 'auto',
          maxWidth: '100%',
          objectFit: 'contain',
        };
      case 'fit-window':
        return {
          ...base,
          maxWidth: '100%',
          maxHeight: '100%',
          width: 'auto',
          height: 'auto',
          objectFit: 'scale-down',
        };
      case 'actual':
        return {
          ...base,
          width: 'auto',
          height: 'auto',
          maxWidth: 'none',
          maxHeight: 'none',
          transform: `scale(${zoomScale}) translate(${panPosition.x / (zoomScale || 1)}px, ${panPosition.y / (zoomScale || 1)}px)`,
          transformOrigin: '0 0',
          cursor: 'grab',
        };
      default:
        return base;
    }
  }, [zoomMode, zoomScale, panPosition, loaded]);

  // Container class for animation
  const containerClass = useMemo(() => {
    const classes = ['page-view'];
    if (isActive) classes.push('page-view-active');
    if (entering) classes.push('page-view-entering');
    if (loaded) classes.push('page-view-loaded');
    return classes.join(' ');
  }, [isActive, entering, loaded]);

  const displayUrl = processedImageUrl || pageUrl;

  if (!displayUrl) {
    return (
      <div className="page-view-loading">
        <div className="page-skeleton" />
        <span className="page-loading-label">Loading page {pageNumber}...</span>
      </div>
    );
  }

  if (error) {
    return (
      <div className="page-view-error">
        <span>⚠️</span>
        <p>Failed to load page {pageNumber}</p>
        <button className="reader-btn" onClick={() => { setError(false); if (imgRef.current) imgRef.current.src = displayUrl; }}>
          Retry
        </button>
      </div>
    );
  }

  return (
    <div ref={containerRef} className={containerClass} style={{ overflow: zoomMode === 'actual' ? 'visible' : 'hidden' }}>
      {!loaded && (
        <div className="page-view-loading">
          <div className="page-skeleton" />
          <span className="page-loading-label">Loading page {pageNumber}...</span>
        </div>
      )}
      <img
        ref={imgRef}
        src={displayUrl}
        alt={`Page ${pageNumber}`}
        style={imageStyle}
        onLoad={handleLoad}
        onError={handleError}
        draggable={false}
        className={loaded ? 'page-image-loaded' : 'page-image-hidden'}
        loading="lazy"
      />
      {/* Translation Overlay */}
      {loaded && imageNaturalSize && (
        <TranslationOverlay
          pageWidth={imageNaturalSize.width}
          pageHeight={imageNaturalSize.height}
          zoomMode={zoomMode}
          zoomScale={zoomScale}
          panPosition={panPosition}
          containerRect={containerRef.current?.getBoundingClientRect() || null}
        />
      )}
      <div className="page-number-overlay">{pageNumber} / {totalPages}</div>
    </div>
  );
};
