import React, { useEffect, useCallback, useRef, useState, useMemo } from 'react';
import { useReaderStore } from '../../stores/readerStore';
import { PageView } from './PageView';
import { OverlayModeSelector, OverlayDebugPanel, PageDisplayModeSelector } from './TranslationOverlay';
import { MockBackendIndicator } from './MockBackendIndicator';
import { useOverlayStore } from '../../stores/overlayStore';
import type { Bookmark } from '../../types';

export const ReaderView: React.FC = () => {
  const {
    comic,
    currentPage,
    pages,
    pageUrls,
    isLoading,
    isProcessing,
    zoomMode,
    readerMode,
    scrollMode,
    panPosition,
    zoomScale,
    isFullscreen,
    showToolbar,
    bookmarks,
    memoryEstimate,
    navigateToPage,
    nextPage,
    prevPage,
    closeReader,
    setZoomMode,
    setReaderMode,
    setPanPosition,
    setZoomScale,
    toggleFullscreen,
    toggleFocusMode,
    setShowToolbar,
    addBookmarkCurrentPage,
    removeBookmark,
    goToBookmark,
    loadBookmarks,
    preloadPage,
  } = useReaderStore();

  // ─── UI State ───────────────────────────────────────────────────────────

  const [showGoTo, setShowGoTo] = useState(false);
  const [gotoValue, setGotoValue] = useState('');
  const [showShortcuts, setShowShortcuts] = useState(false);
  const [showZoomSlider, setShowZoomSlider] = useState(false);
  const [isDragging, setIsDragging] = useState(false);
  const [dragStart, setDragStart] = useState({ x: 0, y: 0 });
  const [showBookmarks, setShowBookmarks] = useState(false);
  const autoHideTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  const [uiVisible, setUiVisible] = useState(true);
  const readerRef = useRef<HTMLDivElement>(null);
  const scrollContainerRef = useRef<HTMLDivElement>(null);
  const horizontalScrollRef = useRef<HTMLDivElement>(null);
  const zoomScaleRef = useRef(zoomScale);
  zoomScaleRef.current = zoomScale;

  const totalPages = pages.length;

  // ─── Mode Cycling ─────────────────────────────────────────────────────

  const cycleReaderMode = useCallback(() => {
    const modes: Array<'single' | 'double' | 'scroll' | 'horizontal' | 'manga' | 'webtoon'> =
      ['single', 'double', 'scroll', 'horizontal', 'manga', 'webtoon'];
    const idx = modes.indexOf(readerMode);
    setReaderMode(modes[(idx + 1) % modes.length]);
  }, [readerMode, setReaderMode]);

  const cycleZoomMode = useCallback(() => {
    const modes: Array<'fit-width' | 'fit-height' | 'fit-window' | 'actual'> =
      ['fit-width', 'fit-height', 'fit-window', 'actual'];
    const idx = modes.indexOf(zoomMode);
    setZoomMode(modes[(idx + 1) % modes.length]);
  }, [zoomMode, setZoomMode]);

  // ─── Keyboard Shortcuts ───────────────────────────────────────────────

  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      if (
        e.target instanceof HTMLInputElement ||
        e.target instanceof HTMLTextAreaElement ||
        e.target instanceof HTMLSelectElement
      ) {
        if (e.key === 'Escape') {
          setShowGoTo(false);
          setShowShortcuts(false);
          setShowZoomSlider(false);
          setShowBookmarks(false);
        }
        return;
      }

      switch (e.key) {
        case 'ArrowRight':
        case 'ArrowDown':
          e.preventDefault();
          if (readerMode === 'horizontal') {
            horizontalScrollRef.current?.scrollBy({ left: window.innerWidth * 0.9, behavior: 'smooth' });
          } else if (scrollMode || readerMode === 'webtoon') {
            scrollContainerRef.current?.scrollBy({ top: window.innerHeight * 0.9, behavior: 'smooth' });
          } else {
            readerMode === 'manga' ? prevPage() : nextPage();
          }
          break;

        case 'ArrowLeft':
        case 'ArrowUp':
          e.preventDefault();
          if (readerMode === 'horizontal') {
            horizontalScrollRef.current?.scrollBy({ left: -window.innerWidth * 0.9, behavior: 'smooth' });
          } else if (scrollMode || readerMode === 'webtoon') {
            scrollContainerRef.current?.scrollBy({ top: -window.innerHeight * 0.9, behavior: 'smooth' });
          } else {
            readerMode === 'manga' ? nextPage() : prevPage();
          }
          break;

        case ' ':
          e.preventDefault();
          readerMode === 'manga' ? prevPage() : nextPage();
          break;

        case 'Home':
          e.preventDefault();
          navigateToPage(1);
          break;

        case 'End':
          e.preventDefault();
          navigateToPage(totalPages);
          break;

        case 'g':
          if (!e.ctrlKey && !e.metaKey) {
            e.preventDefault();
            setShowGoTo(true);
            setGotoValue('');
          }
          break;

        case 'Escape':
          if (showGoTo) { setShowGoTo(false); setGotoValue(''); }
          else if (showShortcuts) { setShowShortcuts(false); }
          else if (showBookmarks) { setShowBookmarks(false); }
          else if (showZoomSlider) { setShowZoomSlider(false); }
          else if (isFullscreen) { document.exitFullscreen(); }
          else { closeReader(); }
          break;

        case 'Enter':
          if (showGoTo && gotoValue) {
            const page = parseInt(gotoValue, 10);
            if (page >= 1 && page <= totalPages) navigateToPage(page);
            setShowGoTo(false);
            setGotoValue('');
          }
          break;

        case 's':
          if (!e.ctrlKey && !e.metaKey) { e.preventDefault(); cycleReaderMode(); }
          break;

        case 'z':
          if (!e.ctrlKey && !e.metaKey) { e.preventDefault(); cycleZoomMode(); }
          break;

        case 'f':
          if (!e.ctrlKey && !e.metaKey) { e.preventDefault(); toggleFullscreen(); }
          break;

        case '?':
          e.preventDefault();
          setShowShortcuts((prev) => !prev);
          break;

        case 'b':
          if (!e.ctrlKey && !e.metaKey) { e.preventDefault(); setShowBookmarks(p => !p); }
          break;

        case 'o':
          if (!e.ctrlKey && !e.metaKey) { e.preventDefault(); toggleFocusMode(); }
          break;

        case 'h':
          if (!e.ctrlKey && !e.metaKey) { e.preventDefault(); setShowToolbar(!showToolbar); }
          break;
      }
    };

    window.addEventListener('keydown', handleKeyDown);
    return () => window.removeEventListener('keydown', handleKeyDown);
  }, [nextPage, prevPage, navigateToPage, totalPages, showGoTo, gotoValue, readerMode, scrollMode, isFullscreen, showToolbar, setShowToolbar, toggleFullscreen, toggleFocusMode, closeReader, cycleReaderMode, cycleZoomMode]);

  // ─── Auto-hide toolbar in fullscreen ─────────────────────────────────

  useEffect(() => {
    if (!isFullscreen) {
      setUiVisible(true);
      return;
    }

    const handleMouseMove = () => {
      setUiVisible(true);
      if (autoHideTimerRef.current) clearTimeout(autoHideTimerRef.current);
      autoHideTimerRef.current = setTimeout(() => setUiVisible(false), 2500);
    };

    window.addEventListener('mousemove', handleMouseMove);
    return () => {
      window.removeEventListener('mousemove', handleMouseMove);
      if (autoHideTimerRef.current) {
        clearTimeout(autoHideTimerRef.current);
        autoHideTimerRef.current = null;
      }
    };
  }, [isFullscreen]);

  // ─── Scroll handler for vertical/scroll mode ─────────────────────────

  useEffect(() => {
    if ((!scrollMode && readerMode !== 'webtoon') || readerMode === 'horizontal' || totalPages === 0) return;

    const container = scrollContainerRef.current;
    if (!container) return;

    const handleScroll = () => {
      const containerRect = container.getBoundingClientRect();
      const pageElements = container.querySelectorAll<HTMLElement>('[data-page]');
      let bestPage = -1;
      let bestVisibility = 0;

      pageElements.forEach((el) => {
        const rect = el.getBoundingClientRect();
        const visibleTop = Math.max(rect.top, containerRect.top);
        const visibleBottom = Math.min(rect.bottom, containerRect.bottom);
        const visible = Math.max(0, visibleBottom - visibleTop);

        if (visible > bestVisibility) {
          bestVisibility = visible;
          bestPage = parseInt(el.dataset.page || '0', 10);
        }
      });

      if (bestPage > 0 && bestPage !== currentPage) {
        navigateToPage(bestPage);
      }

      for (let i = 0; i < pageElements.length; i++) {
        const rect = pageElements[i].getBoundingClientRect();
        if (rect.bottom >= containerRect.top - 1200 && rect.top <= containerRect.bottom + 1200) {
          const pageNum = parseInt(pageElements[i].dataset.page || '0', 10);
          if (pageNum > 0) preloadPage(pageNum);
        }
      }
    };

    container.addEventListener('scroll', handleScroll, { passive: true });
    handleScroll();
    return () => container.removeEventListener('scroll', handleScroll);
  }, [scrollMode, readerMode, totalPages, preloadPage, currentPage, navigateToPage]);

  // ─── Scroll handler for horizontal scroll mode ───────────────────────

  useEffect(() => {
    if (readerMode !== 'horizontal' || totalPages === 0) return;

    const container = horizontalScrollRef.current;
    if (!container) return;

    const handleScroll = () => {
      const containerRect = container.getBoundingClientRect();
      const pageElements = container.querySelectorAll<HTMLElement>('[data-page]');
      let bestPage = -1;
      let bestVisibility = 0;

      pageElements.forEach((el) => {
        const rect = el.getBoundingClientRect();
        const visibleLeft = Math.max(rect.left, containerRect.left);
        const visibleRight = Math.min(rect.right, containerRect.right);
        const visible = Math.max(0, visibleRight - visibleLeft);

        if (visible > bestVisibility) {
          bestVisibility = visible;
          bestPage = parseInt(el.dataset.page || '0', 10);
        }
      });

      if (bestPage > 0 && bestPage !== currentPage) navigateToPage(bestPage);

      for (let i = 0; i < pageElements.length; i++) {
        const rect = pageElements[i].getBoundingClientRect();
        if (rect.right >= containerRect.left - 1200 && rect.left <= containerRect.right + 1200) {
          const pageNum = parseInt(pageElements[i].dataset.page || '0', 10);
          if (pageNum > 0) preloadPage(pageNum);
        }
      }
    };

    container.addEventListener('scroll', handleScroll, { passive: true });
    handleScroll();
    return () => container.removeEventListener('scroll', handleScroll);
  }, [readerMode, totalPages, preloadPage, currentPage, navigateToPage]);

  // ─── Focus reader on mount ───────────────────────────────────────────

  useEffect(() => {
    readerRef.current?.focus();
    loadBookmarks();
  }, []);

  // ─── Mouse Wheel for zoom (Ctrl+Wheel) ──────────────────────────────

  const handleWheel = useCallback(
    (e: React.WheelEvent) => {
      if (e.ctrlKey || e.metaKey) {
        e.preventDefault();
        const delta = e.deltaY > 0 ? -0.1 : 0.1;
        const newScale = Math.max(0.25, Math.min(8, zoomScaleRef.current + delta));
        setZoomScale(newScale);
        setZoomMode('actual');
        return;
      }
      if (zoomMode !== 'actual') return;
      e.preventDefault();
      const delta = e.deltaY > 0 ? -0.1 : 0.1;
      setZoomScale(Math.max(0.25, Math.min(8, zoomScaleRef.current + delta)));
    },
    [zoomMode, setZoomScale, setZoomMode]
  );

  // ─── Pan (drag) support ────────────────────────────────────────────

  const handleMouseDown = useCallback(
    (e: React.MouseEvent) => {
      if (zoomMode !== 'actual') {
        if (e.button === 3) { e.preventDefault(); readerMode === 'manga' ? prevPage() : nextPage(); return; }
        if (e.button === 4) { e.preventDefault(); readerMode === 'manga' ? nextPage() : prevPage(); return; }
        return;
      }
      if (e.button !== 0) return;
      setIsDragging(true);
      setDragStart({ x: e.clientX - panPosition.x, y: e.clientY - panPosition.y });
      e.preventDefault();
    },
    [zoomMode, panPosition, readerMode]
  );

  const handleMouseMove = useCallback(
    (e: React.MouseEvent) => {
      if (!isDragging || zoomMode !== 'actual') return;
      setPanPosition({ x: e.clientX - dragStart.x, y: e.clientY - dragStart.y });
    },
    [isDragging, zoomMode, dragStart, setPanPosition]
  );

  const handleMouseUp = useCallback(() => setIsDragging(false), []);

  // ─── Double-click zoom toggle ───────────────────────────────────────

  const handleDoubleClick = useCallback(
    (e: React.MouseEvent) => {
      e.preventDefault();
      if (zoomMode === 'actual') {
        setZoomMode('fit-width');
        setPanPosition({ x: 0, y: 0 });
        setZoomScale(1);
      } else {
        setZoomMode('actual');
        setZoomScale(1.5);
      }
    },
    [zoomMode, setZoomMode, setPanPosition, setZoomScale]
  );

  // ─── Click navigation for single/double/manga modes ─────────────────

  const handlePageClick = useCallback(
    (e: React.MouseEvent) => {
      if (zoomMode === 'actual') return;
      const rect = e.currentTarget.getBoundingClientRect();
      const x = e.clientX - rect.left;
      const width = rect.width;

      if (readerMode === 'manga') {
        // Manga RTL: left side = forward in story (lower page#), right side = backward (higher page#)
        if (x < width * 0.33) { nextPage(); }
        else if (x > width * 0.66) { prevPage(); }
      } else {
        if (x < width * 0.33) { prevPage(); }
        else if (x > width * 0.66) { nextPage(); }
      }
    },
    [prevPage, nextPage, zoomMode, readerMode]
  );

  // ─── Go to page handler ─────────────────────────────────────────

  const handleGoToSubmit = useCallback(
    (e: React.FormEvent) => {
      e.preventDefault();
      if (gotoValue) {
        const page = parseInt(gotoValue, 10);
        if (page >= 1 && page <= totalPages) navigateToPage(page);
        setShowGoTo(false);
        setGotoValue('');
      }
    },
    [gotoValue, totalPages, navigateToPage]
  );

  // ─── Zoom slider handler ─────────────────────────────────────────

  const handleZoomSlider = useCallback(
    (e: React.ChangeEvent<HTMLInputElement>) => {
      const val = parseInt(e.target.value, 10);
      const scale = val / 100;
      setZoomScale(scale);
      setZoomMode('actual');
    },
    [setZoomScale, setZoomMode]
  );

  // ─── Bookmark current page ───────────────────────────────────────

  const handleAddBookmark = useCallback(() => {
    addBookmarkCurrentPage();
    loadBookmarks();
  }, [addBookmarkCurrentPage, loadBookmarks]);

  // ─── Close handler ───────────────────────────────────────────────

  const handleClose = useCallback(() => closeReader(), [closeReader]);

  // ─── Page helpers ───────────────────────────────────────────────

  const nextPageData = useMemo(() => {
    if (readerMode !== 'double') return null;
    const next = currentPage + 1;
    return pages.find((p) => p.page_number === next) || null;
  }, [pages, currentPage, readerMode]);

  const mangaPrevPageData = useMemo(() => {
    if (readerMode !== 'manga') return null;
    const prev = currentPage - 1;
    return pages.find((p) => p.page_number === prev) || null;
  }, [pages, currentPage, readerMode]);

  const progressPercent = useMemo(() => {
    if (totalPages <= 1) return 0;
    return ((currentPage - 1) / (totalPages - 1)) * 100;
  }, [currentPage, totalPages]);

  // ─── Load overlay config on mount ──────────────────────────────────
  useEffect(() => {
    useOverlayStore.getState().loadConfig();
    useOverlayStore.getState().loadStyle();
    useOverlayStore.getState().loadImageProcessingConfig();
  }, []);

  // ─── Trigger image processing when page display mode changes ───────
  const { pageDisplayMode, processPageImage, processedImageUrl } = useOverlayStore();
  const currentPageMeta = pages.find(p => p.page_number === currentPage);

  useEffect(() => {
    if (!comic || !currentPageMeta || pageDisplayMode === 'original') return;

    const pageHash = currentPageMeta.image_hash || '';
    
    // Trigger processing for clean modes
    if (pageDisplayMode === 'clean_bubble' || pageDisplayMode === 'clean_bubble_overlay') {
      processPageImage(
        currentPageMeta.id,
        currentPage,
        comic.id,
        pageHash,
        pageDisplayMode
      );
    }
  }, [pageDisplayMode, currentPage, comic?.id]);

  // ─── Render: No comic ───────────────────────────────────────────

  if (!comic) return null;

  // ─── Zoom Slider ────────────────────────────────────────────────

  const ZoomSlider = (
    <div className="reader-zoom-slider-container" onMouseEnter={() => setShowZoomSlider(true)} onMouseLeave={() => setShowZoomSlider(false)}>
      <button className="reader-btn reader-zoom-toggle" onClick={() => setShowZoomSlider(p => !p)} title="Zoom (Ctrl+Wheel)">
        {Math.round(zoomScale * 100)}%
      </button>
      {(showZoomSlider || zoomMode === 'actual') && (
        <div className="reader-zoom-slider">
          <input type="range" min={25} max={800} value={Math.round(zoomScale * 100)} onChange={handleZoomSlider} className="reader-range" />
          <div className="reader-zoom-labels">
            <span>25%</span>
            <span>{Math.round(zoomScale * 100)}%</span>
            <span>800%</span>
          </div>
        </div>
      )}
    </div>
  );

  // ─── Page Slider ─────────────────────────────────────────────────

  const PageSlider = (
    <div className="reader-page-slider-container">
      <input type="range" min={1} max={totalPages} value={currentPage}
        onChange={(e) => navigateToPage(parseInt(e.target.value, 10))}
        className="reader-range reader-page-range" />
    </div>
  );

  // ─── Bottom Bar (shared across all modes) ─────────────────────────

  const BottomBar = (
    <div className={`reader-bottombar ${!showToolbar || !uiVisible ? 'reader-bottombar-hidden' : ''}`}>
      <div className="reader-bottombar-main">
        <div className="reader-page-info">
          {isProcessing && <span className="reader-processing">Loading...</span>}
          <span>Page {currentPage} of {totalPages}</span>
          <span className="reader-memory-info">{memoryEstimate}</span>
        </div>
        {PageSlider}
        <div className="reader-page-actions">
          <button className="reader-btn reader-goto-btn" onClick={(e) => { e.stopPropagation(); setShowGoTo(!showGoTo); setGotoValue(''); }} title="Go to page (G)">Go to page</button>
          <button className="reader-btn" onClick={handleAddBookmark} title="Bookmark this page (B)">🔖</button>
          <button className="reader-btn" onClick={() => setShowBookmarks(p => !p)} title="Show bookmarks">
            📑 {bookmarks.length > 0 && <span className="reader-badge">{bookmarks.length}</span>}
          </button>
          <button className="reader-btn" onClick={(e) => { e.stopPropagation(); setShowShortcuts(!showShortcuts); }} title="Keyboard Shortcuts (?)">⌨ ?</button>
        </div>
      </div>
      <div className="reader-progress"><div className="reader-progress-fill" style={{ width: `${progressPercent}%` }} /></div>
    </div>
  );

  // ─── Top Bar Buttons ────────────────────────────────────────────

  const modeIcons: Record<string, string> = {
    single: '📄', double: '📑', scroll: '↕', horizontal: '↔', manga: '📖➡', webtoon: '📱'
  };

  const TopBarButtons = (
    <>
      <div className="reader-mode-group">
        {(['single', 'double', 'scroll', 'horizontal', 'manga', 'webtoon'] as const).map(mode => (
          <button key={mode} className={`reader-btn ${readerMode === mode ? 'reader-btn-active' : ''}`}
            onClick={() => setReaderMode(mode)} title={`${mode.charAt(0).toUpperCase() + mode.slice(1)} Mode (S)`}>
            {modeIcons[mode]}
          </button>
        ))}
      </div>
      <div className="reader-separator" />
      <div className="reader-zoom-group">
        {(['fit-width', 'fit-height', 'fit-window', 'actual'] as const).map(mode => (
          <button key={mode} className={`reader-btn ${zoomMode === mode ? 'reader-btn-active' : ''}`}
            onClick={() => setZoomMode(mode)} title={`${mode.replace('-', ' ')} (Z)`}>
            {mode === 'fit-width' ? '⊞W' : mode === 'fit-height' ? '⊞H' : mode === 'fit-window' ? '⊞F' : '1:1'}
          </button>
        ))}
      </div>
      {ZoomSlider}
      <div className="reader-separator" />
      <div className="reader-separator" />
      <PageDisplayModeSelector />
      <div className="reader-separator" />
      <OverlayModeSelector />
      <div className="reader-separator" />
      <MockBackendIndicator />
      <div className="reader-separator" />
      <button className={`reader-btn ${isFullscreen ? 'reader-btn-active' : ''}`} onClick={toggleFullscreen} title="Fullscreen (F)">⛶</button>
      <button className={`reader-btn ${!showToolbar ? 'reader-btn-active' : ''}`} onClick={() => setShowToolbar(!showToolbar)} title="Toggle Toolbar (H)">⊟</button>
      <button className="reader-btn" onClick={toggleFocusMode} title="Focus Mode (O)">◎</button>
    </>
  );

  // ─── Common page wrapper ──────────────────────────────────────────

  const PageWrapper: React.FC<{ pageNumber: number; isActive?: boolean }> = ({ pageNumber, isActive = false }) => {
    const page = pages.find(p => p.page_number === pageNumber);
    return (
      <PageView pageUrl={pageUrls.get(pageNumber) || null} pageNumber={pageNumber} pageId={page?.id || 0} totalPages={totalPages}
        zoomMode={zoomMode} isActive={isActive} panPosition={panPosition} zoomScale={zoomScale}
        processedImageUrl={pageDisplayMode !== 'original' ? processedImageUrl : null} />
    );
  };

  // ─── Topbar Component ────────────────────────────────────────────

  const TopBar = (
    <div className={`reader-topbar ${!showToolbar || !uiVisible ? 'reader-topbar-hidden' : ''}`}>
      <div className="reader-topbar-left">
        <button className="reader-btn reader-btn-back" onClick={handleClose} title="Back to Library (Esc)">← Back</button>
        <div className="reader-title">{comic.title}</div>
      </div>
      <div className="reader-controls">{TopBarButtons}</div>
    </div>
  );

  // ─── Shared modals ──────────────────────────────────────────────

  const Modals = (
    <>
      {showGoTo && <GoToPageModal page={currentPage} total={totalPages} onSubmit={handleGoToSubmit} value={gotoValue} onChange={setGotoValue} onClose={() => setShowGoTo(false)} />}
      {showShortcuts && <ShortcutsHelp onClose={() => setShowShortcuts(false)} />}
      {showBookmarks && <BookmarksModal bookmarks={bookmarks} onGoTo={goToBookmark} onRemove={removeBookmark} onClose={() => setShowBookmarks(false)} currentPage={currentPage} />}
      <OverlayDebugPanel />
    </>
  );

  // ─── Horizontal Scroll Mode ─────────────────────────────────────

  if (readerMode === 'horizontal') {
    return (
      <div className="reader-view" ref={readerRef} tabIndex={-1} onWheel={handleWheel} onDoubleClick={handleDoubleClick}
        onMouseDown={handleMouseDown} onMouseMove={handleMouseMove} onMouseUp={handleMouseUp} onMouseLeave={handleMouseUp}>
        {TopBar}
        <div className="reader-horizontal-container" ref={horizontalScrollRef}>
          <div className="reader-horizontal-content">
            {pages.map((page) => (
              <div key={page.page_number} data-page={page.page_number} className="reader-horizontal-page">
                <PageWrapper pageNumber={page.page_number} isActive={page.page_number === currentPage} />
              </div>
            ))}
          </div>
        </div>
        {BottomBar}
        {Modals}
      </div>
    );
  }

  // ─── Webtoon Mode ─────────────────────────────────────────────

  if (readerMode === 'webtoon') {
    return (
      <div className="reader-view reader-webtoon" ref={readerRef} tabIndex={-1} onWheel={handleWheel} onDoubleClick={handleDoubleClick}
        onMouseDown={handleMouseDown} onMouseMove={handleMouseMove} onMouseUp={handleMouseUp} onMouseLeave={handleMouseUp}>
        {TopBar}
        <div className="reader-webtoon-container" ref={scrollContainerRef}>
          <div className="reader-webtoon-content">
            {pages.map((page) => (
              <div key={page.page_number} data-page={page.page_number} className="reader-webtoon-page">
                <PageWrapper pageNumber={page.page_number} isActive={page.page_number === currentPage} />
              </div>
            ))}
          </div>
        </div>
        {BottomBar}
        {Modals}
      </div>
    );
  }

  // ─── Scroll Mode ─────────────────────────────────────────────

  if (scrollMode) {
    return (
      <div className="reader-view" ref={readerRef} tabIndex={-1} onWheel={handleWheel} onDoubleClick={handleDoubleClick}
        onMouseDown={handleMouseDown} onMouseMove={handleMouseMove} onMouseUp={handleMouseUp} onMouseLeave={handleMouseUp}>
        {TopBar}
        <div className="reader-scroll-container" ref={scrollContainerRef}>
          <div className="reader-scroll-content">
            {pages.map((page) => (
              <div key={page.page_number} data-page={page.page_number}>
                <PageWrapper pageNumber={page.page_number} isActive={page.page_number === currentPage} />
              </div>
            ))}
          </div>
        </div>
        {BottomBar}
        {Modals}
      </div>
    );
  }

  // ─── Manga Mode (RTL double page, all modes share bottom bar structure) ─

  if (readerMode === 'manga') {
    return (
      <div className="reader-view" ref={readerRef} tabIndex={-1} onWheel={handleWheel} onDoubleClick={handleDoubleClick}
        onMouseDown={handleMouseDown} onMouseMove={handleMouseMove} onMouseUp={handleMouseUp} onMouseLeave={handleMouseUp}>
        {TopBar}
        <div className="reader-content reader-manga-content" onClick={handlePageClick}
          style={{ cursor: zoomMode === 'actual' && isDragging ? 'grabbing' : zoomMode === 'actual' ? 'grab' : undefined }}>
          {isLoading ? (
            <div className="reader-loading"><div className="reader-spinner" /><p>Loading comic...</p></div>
          ) : (
            <>
              <div className="reader-double-page reader-manga-double">
                {mangaPrevPageData && (
                  <div className="reader-double-right">
                    <PageWrapper pageNumber={currentPage - 1} isActive />
                  </div>
                )}
                <div className="reader-double-left">
                  <PageWrapper pageNumber={currentPage} isActive />
                </div>
              </div>
              <div className="reader-navigation">
                <button className="nav-btn nav-prev" onClick={(e) => { e.stopPropagation(); nextPage(); }} disabled={currentPage <= 1} title="Next Page (→)">▶</button>
                <button className="nav-btn nav-next" onClick={(e) => { e.stopPropagation(); prevPage(); }} disabled={currentPage >= totalPages} title="Previous Page (←)">◀</button>
              </div>
            </>
          )}
        </div>
        {BottomBar}
        {Modals}
      </div>
    );
  }

  // ─── Single Page & Double Page Modes ──────────────────────────

  return (
    <div className="reader-view" ref={readerRef} tabIndex={-1} onWheel={handleWheel} onDoubleClick={handleDoubleClick}
      onMouseDown={handleMouseDown} onMouseMove={handleMouseMove} onMouseUp={handleMouseUp} onMouseLeave={handleMouseUp}>
      {TopBar}
      <div className="reader-content" onClick={handlePageClick}
        style={{ cursor: zoomMode === 'actual' && isDragging ? 'grabbing' : zoomMode === 'actual' ? 'grab' : undefined }}>
        {isLoading ? (
          <div className="reader-loading"><div className="reader-spinner" /><p>Loading comic...</p></div>
        ) : (
          <>
            {readerMode === 'double' ? (
              <div className="reader-double-page">
                <div className="reader-double-left">
                  <PageWrapper pageNumber={currentPage} isActive />
                </div>
                {nextPageData && (
                  <div className="reader-double-right">
                    <PageWrapper pageNumber={currentPage + 1} isActive />
                  </div>
                )}
              </div>
            ) : (
              <PageWrapper pageNumber={currentPage} isActive />
            )}
            <div className="reader-navigation">
              <button className="nav-btn nav-prev" onClick={(e) => { e.stopPropagation(); prevPage(); }} disabled={currentPage <= 1} title="Previous Page (←)">◀</button>
              <button className="nav-btn nav-next" onClick={(e) => { e.stopPropagation(); nextPage(); }} disabled={currentPage >= totalPages} title="Next Page (→)">▶</button>
            </div>
          </>
        )}
      </div>
      {BottomBar}
      {Modals}
    </div>
  );
};

// ─── GoToPageModal ─────────────────────────────────────────────────────────

const GoToPageModal: React.FC<{
  page: number; total: number; onSubmit: (e: React.FormEvent) => void;
  value: string; onChange: (val: string) => void; onClose: () => void;
}> = ({ page, total, onSubmit, value, onChange, onClose }) => (
  <div className="reader-modal-overlay" onClick={onClose}>
    <div className="reader-modal" onClick={(e) => e.stopPropagation()}>
      <h3>Go to Page</h3>
      <form onSubmit={onSubmit}>
        <input type="number" min={1} max={total} value={value}
          onChange={(e) => onChange(e.target.value)}
          placeholder={`Current: ${page} (1 - ${total})`} autoFocus className="reader-goto-input" />
        <div className="reader-modal-actions">
          <button type="submit" className="reader-btn reader-btn-primary">Go</button>
          <button type="button" className="reader-btn" onClick={onClose}>Cancel</button>
        </div>
      </form>
    </div>
  </div>
);

// ─── ShortcutsHelp ─────────────────────────────────────────────────────────

const ShortcutsHelp: React.FC<{ onClose?: () => void }> = ({ onClose }) => {
  const shortcuts = [
    { key: '← / →', desc: 'Previous / Next page' },
    { key: '↑ / ↓', desc: 'Scroll up / down' },
    { key: 'Space', desc: 'Next page' },
    { key: 'Home / End', desc: 'First / Last page' },
    { key: 'G', desc: 'Go to page' },
    { key: 'Z', desc: 'Cycle zoom mode' },
    { key: 'S', desc: 'Cycle reading mode' },
    { key: 'F', desc: 'Toggle fullscreen' },
    { key: 'H', desc: 'Toggle toolbar' },
    { key: 'O', desc: 'Focus mode' },
    { key: 'B', desc: 'Bookmark page' },
    { key: 'Ctrl+Wheel', desc: 'Zoom in/out' },
    { key: 'Double Click', desc: 'Toggle zoom' },
    { key: 'Mouse 4/5', desc: 'Forward/Back page' },
    { key: 'Esc', desc: 'Close / Back to library' },
    { key: '?', desc: 'Toggle this help' },
  ];

  return (
    <div className="reader-modal-overlay" onClick={onClose}>
      <div className="reader-modal reader-modal-shortcuts" onClick={(e) => e.stopPropagation()}>
        <h3>Keyboard Shortcuts</h3>
        <div className="shortcuts-grid">
          {shortcuts.map((s) => (
            <div key={s.key} className="shortcut-row">
              <kbd>{s.key}</kbd>
              <span>{s.desc}</span>
            </div>
          ))}
        </div>
        <div className="reader-modal-actions">
          <button className="reader-btn reader-btn-primary" onClick={onClose}>Close</button>
        </div>
      </div>
    </div>
  );
};

// ─── BookmarksModal ────────────────────────────────────────────────────────

const BookmarksModal: React.FC<{
  bookmarks: Bookmark[]; onGoTo: (page: number) => void;
  onRemove: (id: number) => void; onClose: () => void; currentPage: number;
}> = ({ bookmarks, onGoTo, onRemove, onClose, currentPage }) => (
  <div className="reader-modal-overlay" onClick={onClose}>
    <div className="reader-modal reader-modal-bookmarks" onClick={(e) => e.stopPropagation()}>
      <h3>Bookmarks ({bookmarks.length})</h3>
      {bookmarks.length === 0 ? (
        <p style={{ color: 'var(--text-secondary)', fontSize: 13, margin: '16px 0' }}>
          No bookmarks yet. Press B to bookmark the current page.
        </p>
      ) : (
        <div className="reader-bookmarks-list">
          {bookmarks.map((bm) => (
            <div key={bm.id}
              className={`reader-bookmark-item ${bm.page_number === currentPage ? 'reader-bookmark-current' : ''}`}
              onClick={() => { onGoTo(bm.page_number); onClose(); }}>
              <span className="reader-bookmark-icon">🔖</span>
              <div className="reader-bookmark-info">
                <span className="reader-bookmark-page">Page {bm.page_number}</span>
                {bm.label && <span className="reader-bookmark-label">{bm.label}</span>}
              </div>
              <button className="reader-btn reader-bookmark-remove" onClick={(e) => { e.stopPropagation(); onRemove(bm.id); }} title="Remove bookmark">✕</button>
            </div>
          ))}
        </div>
      )}
      <div className="reader-modal-actions">
        <button className="reader-btn reader-btn-primary" onClick={onClose}>Close</button>
      </div>
    </div>
  </div>
);
