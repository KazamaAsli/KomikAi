import React, { useMemo } from 'react';
import { useOverlayStore, type OverlayRegionData, type OverlayStyle, type OverlayConfig, type DisplayMode, type PageDisplayMode } from '../../stores/overlayStore';

interface TranslationOverlayProps {
  pageWidth: number;
  pageHeight: number;
  zoomMode: string;
  zoomScale: number;
  panPosition: { x: number; y: number };
  containerRect?: DOMRect | null;
}

/** Convert RGBA color object to CSS string */
function rgbaToString(color: { r: number; g: number; b: number; a: number }): string {
  return `rgba(${color.r}, ${color.g}, ${color.b}, ${color.a / 255})`;
}

/** Get CSS text alignment based on bubble type */
function getTextAlignment(bubbleType: string): React.CSSProperties['textAlign'] {
  switch (bubbleType) {
    case 'caption': return 'left';
    case 'narration': return 'left';
    case 'thought': return 'center';
    default: return 'center';
  }
}

/** Individual overlay region component */
const OverlayBubble: React.FC<{
  region: OverlayRegionData;
  style: OverlayStyle;
  config: OverlayConfig;
  scaleX: number;
  scaleY: number;
  zoomScale: number;
}> = ({ region, style, config, scaleX, scaleY, zoomScale }) => {
  const x = region.bbox_x * scaleX;
  const y = region.bbox_y * scaleY;
  const width = region.bbox_width * scaleX;
  const height = region.bbox_height * scaleY;

  const textAlign = getTextAlignment(region.bubble_type);
  const isDebug = config.display_mode === 'Debug';
  const isOverlayOnly = config.display_mode === 'OverlayOnly';
  const isSemiTransparent = config.display_mode === 'SemiTransparent';
  const isBackgroundBox = config.display_mode === 'BackgroundBox';

  // Compute font size from layout data or use default
  const fontSize = region.layout?.font_size
    ? (region.layout.font_size * zoomScale)
    : (style.font.font_size * zoomScale);

  const adjustedFontSize = Math.max(
    style.font.min_font_size * zoomScale,
    Math.min(fontSize, style.font.max_font_size * zoomScale)
  );

  // Determine background style
  const bgStyle: React.CSSProperties = {};
  if (isBackgroundBox || isSemiTransparent) {
    bgStyle.background = isSemiTransparent
      ? `rgba(0, 0, 0, ${config.opacity})`
      : rgbaToString(style.background.color);
    bgStyle.borderRadius = `${style.background.border_radius}px`;
    bgStyle.padding = `${style.background.padding * zoomScale}px`;
  }

  // Text shadow (outline simulation via multiple text-shadows)
  const outlineShadows = style.outline.enabled
    ? `${style.outline.width}px ${style.outline.width}px 0 ${rgbaToString(style.outline.color)},
       -${style.outline.width}px ${style.outline.width}px 0 ${rgbaToString(style.outline.color)},
       ${style.outline.width}px -${style.outline.width}px 0 ${rgbaToString(style.outline.color)},
       -${style.outline.width}px -${style.outline.width}px 0 ${rgbaToString(style.outline.color)}`
    : 'none';

  // Box shadow
  const boxShadow = style.shadow.enabled
    ? `${style.shadow.offset_x}px ${style.shadow.offset_y}px ${style.shadow.blur}px ${rgbaToString(style.shadow.color)}`
    : 'none';

  return (
    <div
      className={`translation-bubble ${isDebug ? 'translation-bubble-debug' : ''}`}
      style={{
        position: 'absolute',
        left: x,
        top: y,
        width,
        height,
        pointerEvents: 'none',
        zIndex: 10,
        display: 'flex',
        alignItems: 'center',
        justifyContent: 'center',
        overflow: 'hidden',
        opacity: isOverlayOnly ? 1 : config.opacity,
        ...bgStyle,
        boxShadow: isBackgroundBox || isSemiTransparent ? boxShadow : 'none',
      }}
    >
      {/* Translated text */}
      <div
        className="translation-text"
        style={{
          color: rgbaToString(style.text_color),
          fontSize: adjustedFontSize,
          fontWeight: style.font.font_weight === 'bold' ? 700 : style.font.font_weight === 'light' ? 300 : 400,
          fontFamily: `${style.font.font_family}, ${style.font.fallback_font}`,
          textAlign,
          lineHeight: style.line_height,
          letterSpacing: `${style.letter_spacing}px`,
          textShadow: style.outline.enabled ? outlineShadows : 'none',
          width: '100%',
          padding: '0 2px',
          wordBreak: 'break-word',
          overflow: 'hidden',
          display: '-webkit-box',
          WebkitLineClamp: region.layout?.line_count || 10,
          WebkitBoxOrient: 'vertical',
        } as React.CSSProperties}
      >
        {region.layout?.lines
          ? region.layout.lines.map((line, i) => (
              <span key={i}>
                {line}
                {i < (region.layout?.lines?.length ?? 0) - 1 && <br />}
              </span>
            ))
          : region.translated_text}
      </div>

      {/* Debug overlay */}
      {isDebug && (
        <div className="debug-overlay-info">
          <div className="debug-bubble-border" />
          <div className="debug-label">
            <span>ID:{region.region_id}</span>
            <span>{region.bubble_type}</span>
            {region.ocr_confidence != null && (
              <span>OCR:{(region.ocr_confidence * 100).toFixed(0)}%</span>
            )}
            {region.translation_confidence != null && (
              <span>TR:{(region.translation_confidence * 100).toFixed(0)}%</span>
            )}
            <span>Font:{adjustedFontSize.toFixed(0)}px</span>
            {region.layout?.overflow && <span className="debug-warn">⚠OVERFLOW</span>}
          </div>
        </div>
      )}

      {/* Show original text in debug mode */}
      {isDebug && region.original_text && (
        <div className="debug-original-text">
          <span>{region.original_text}</span>
        </div>
      )}
    </div>
  );
};

/** Main TranslationOverlay component */
export const TranslationOverlay: React.FC<TranslationOverlayProps> = ({
  pageWidth,
  pageHeight,
  zoomMode,
  zoomScale,
  panPosition,
  containerRect,
}) => {
  const { overlayData, config, style, isEnabled } = useOverlayStore();

  // Calculate scale factors based on zoom mode and container size
  // NOTE: useMemo MUST be called before any early return (Rules of Hooks)
  const { scaleX, scaleY } = useMemo(() => {
    if (!containerRect) return { scaleX: zoomScale, scaleY: zoomScale };

    let sx = zoomScale;
    let sy = zoomScale;

    switch (zoomMode) {
      case 'fit-width':
        sx = containerRect.width / pageWidth;
        sy = containerRect.width / pageWidth;
        break;
      case 'fit-height':
        sx = containerRect.height / pageHeight;
        sy = containerRect.height / pageHeight;
        break;
      case 'fit-window':
        sx = Math.min(containerRect.width / pageWidth, containerRect.height / pageHeight);
        sy = sx;
        break;
      case 'actual':
        sx = zoomScale;
        sy = zoomScale;
        break;
    }

    return { scaleX: sx, scaleY: sy };
  }, [pageWidth, pageHeight, zoomMode, zoomScale, containerRect]);

  // Don't render if overlay is disabled or no data
  if (!isEnabled || !overlayData || !config || !style) {
    return null;
  }

  const regions = overlayData.page_overlay.regions;

  if (regions.length === 0) {
    return null;
  }

  return (
    <div
      className="translation-overlay-container"
      style={{
        position: 'absolute',
        top: 0,
        left: 0,
        width: '100%',
        height: '100%',
        pointerEvents: 'none',
        zIndex: 5,
        transform: `translate(${panPosition.x}px, ${panPosition.y}px)`,
      }}
    >
      {regions.map((region) => (
        <OverlayBubble
          key={`${region.region_id}-${region.region_index}`}
          region={region}
          style={style}
          config={config}
          scaleX={scaleX}
          scaleY={scaleY}
          zoomScale={zoomScale}
        />
      ))}
    </div>
  );
};

/** Debug panel component for overlay */
export const OverlayDebugPanel: React.FC = () => {
  const { overlayData, showDebugPanel, toggleDebugPanel } = useOverlayStore();

  if (!showDebugPanel || !overlayData) return null;

  const stats = overlayData.render_stats;
  const debug = overlayData.debug_data;

  return (
    <div className="overlay-debug-panel" onClick={(e) => e.stopPropagation()}>
      <div className="overlay-debug-header">
        <h4>Overlay Debug</h4>
        <button className="reader-btn reader-btn-small" onClick={toggleDebugPanel}>✕</button>
      </div>
      <div className="overlay-debug-content">
        <div className="debug-stat">
          <span className="debug-stat-label">Regions</span>
          <span className="debug-stat-value">{stats.total_regions}</span>
        </div>
        <div className="debug-stat">
          <span className="debug-stat-label">Layout Time</span>
          <span className="debug-stat-value">{stats.layout_time_ms.toFixed(1)}ms</span>
        </div>
        <div className="debug-stat">
          <span className="debug-stat-label">Total Time</span>
          <span className="debug-stat-value">{stats.total_processing_time_ms.toFixed(1)}ms</span>
        </div>
        <div className="debug-stat">
          <span className="debug-stat-label">Memory</span>
          <span className="debug-stat-value">{(stats.memory_estimate_bytes / 1024).toFixed(0)}KB</span>
        </div>
        {debug && (
          <>
            <div className="debug-stat">
              <span className="debug-stat-label">Total Bubbles</span>
              <span className="debug-stat-value">{debug.total_bubbles}</span>
            </div>
            <div className="debug-stat">
              <span className="debug-stat-label">Matched</span>
              <span className="debug-stat-value">{debug.total_matched}</span>
            </div>
          </>
        )}
      </div>
    </div>
  );
};

/** Overlay mode selector component */
export const OverlayModeSelector: React.FC = () => {
  const { displayMode, setDisplayMode, isEnabled, toggleOverlay, autoHide, toggleAutoHide } = useOverlayStore();

  const modes: Array<{ value: DisplayMode; label: string; icon: string }> = [
    { value: 'SemiTransparent', label: 'Semi', icon: '🔲' },
    { value: 'OverlayOnly', label: 'Text', icon: '🔤' },
    { value: 'BackgroundBox', label: 'Box', icon: '📦' },
    { value: 'Debug', label: 'Debug', icon: '🔍' },
  ];

  return (
    <div className="overlay-mode-selector">
      <button
        className={`reader-btn ${isEnabled ? 'reader-btn-active' : ''}`}
        onClick={toggleOverlay}
        title="Toggle Translation Overlay"
      >
        {isEnabled ? '🔄 ON' : '🚫 OFF'}
      </button>
      {isEnabled && (
        <>
          <div className="reader-separator" />
          {modes.map((mode) => (
            <button
              key={mode.value}
              className={`reader-btn ${displayMode === mode.value ? 'reader-btn-active' : ''}`}
              onClick={() => setDisplayMode(mode.value)}
              title={mode.label}
            >
              {mode.icon}
            </button>
          ))}
          <div className="reader-separator" />
          <button
            className={`reader-btn ${autoHide ? 'reader-btn-active' : ''}`}
            onClick={toggleAutoHide}
            title="Auto-hide overlay"
          >
            {autoHide ? '👁 Hide' : '👁 Show'}
          </button>
        </>
      )}
    </div>
  );
};

/** Page display mode selector (Original / Overlay / Clean Bubble / Clean Bubble+Overlay) */
export const PageDisplayModeSelector: React.FC = () => {
  const { pageDisplayMode, setPageDisplayMode } = useOverlayStore();

  const displayModes: Array<{ value: PageDisplayMode; label: string; icon: string }> = [
    { value: 'original', label: 'Original', icon: '🖼' },
    { value: 'overlay', label: 'Overlay', icon: '🔤' },
    { value: 'clean_bubble', label: 'Clean', icon: '✨' },
    { value: 'clean_bubble_overlay', label: 'Clean+Over', icon: '🌟' },
  ];

  return (
    <div className="page-mode-selector">
      {displayModes.map((mode) => (
        <button
          key={mode.value}
          className={`reader-btn ${pageDisplayMode === mode.value ? 'reader-btn-active' : ''}`}
          onClick={() => setPageDisplayMode(mode.value)}
          title={mode.label}
        >
          {mode.icon}
        </button>
      ))}
    </div>
  );
};
