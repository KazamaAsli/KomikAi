import React from 'react';

type IconSize = 14 | 16 | 18 | 20 | 24 | 28 | 32 | 48 | 64;

interface IconProps {
  size?: IconSize;
  className?: string;
  style?: React.CSSProperties;
  color?: string;
}

const defaultProps = (size: IconSize = 18): { width: number; height: number; viewBox: string } => ({
  width: size,
  height: size,
  viewBox: '0 0 24 24',
});

// ─── Navigation Icons ─────────────────────────────────────────────────────

export const IconLibrary: React.FC<IconProps> = ({ size = 18, className, style, color = 'currentColor' }) => (
  <svg {...defaultProps(size)} className={className} style={style} fill="none" stroke={color} strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
    <path d="M4 19.5A2.5 2.5 0 0 1 6.5 17H20" />
    <path d="M6.5 2H20v20H6.5A2.5 2.5 0 0 1 4 19.5v-15A2.5 2.5 0 0 1 6.5 2z" />
    <line x1="8" y1="7" x2="16" y2="7" /><line x1="8" y1="11" x2="14" y2="11" />
  </svg>
);

export const IconContinueReading: React.FC<IconProps> = ({ size = 18, className, style, color = 'currentColor' }) => (
  <svg {...defaultProps(size)} className={className} style={style} fill="none" stroke={color} strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
    <path d="M2 3h6a4 4 0 0 1 4 4v14a3 3 0 0 0-3-3H2z" />
    <path d="M22 3h-6a4 4 0 0 0-4 4v14a3 3 0 0 1 3-3h7z" />
  </svg>
);

export const IconBookmark: React.FC<IconProps> = ({ size = 18, className, style, color = 'currentColor' }) => (
  <svg {...defaultProps(size)} className={className} style={style} fill="none" stroke={color} strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
    <path d="M19 21l-7-5-7 5V5a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2z" />
  </svg>
);

export const IconBatch: React.FC<IconProps> = ({ size = 18, className, style, color = 'currentColor' }) => (
  <svg {...defaultProps(size)} className={className} style={style} fill="none" stroke={color} strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
    <polyline points="13 2 3 14 12 14 11 22 21 10 12 10 13 2" />
  </svg>
);

export const IconSearch: React.FC<IconProps> = ({ size = 18, className, style, color = 'currentColor' }) => (
  <svg {...defaultProps(size)} className={className} style={style} fill="none" stroke={color} strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
    <circle cx="11" cy="11" r="8" /><line x1="21" y1="21" x2="16.65" y2="16.65" />
  </svg>
);

export const IconSettings: React.FC<IconProps> = ({ size = 18, className, style, color = 'currentColor' }) => (
  <svg {...defaultProps(size)} className={className} style={style} fill="none" stroke={color} strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
    <circle cx="12" cy="12" r="3" />
    <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83-2.83l.06-.06A1.65 1.65 0 0 0 4.68 15a1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 2.83-2.83l.06.06A1.65 1.65 0 0 0 9 4.68a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 2.83l-.06.06A1.65 1.65 0 0 0 19.4 9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z" />
  </svg>
);

export const IconClose: React.FC<IconProps> = ({ size = 18, className, style, color = 'currentColor' }) => (
  <svg {...defaultProps(size)} className={className} style={style} fill="none" stroke={color} strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
    <line x1="18" y1="6" x2="6" y2="18" /><line x1="6" y1="6" x2="18" y2="18" />
  </svg>
);

export const IconCheck: React.FC<IconProps> = ({ size = 18, className, style, color = 'currentColor' }) => (
  <svg {...defaultProps(size)} className={className} style={style} fill="none" stroke={color} strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
    <polyline points="20 6 9 17 4 12" />
  </svg>
);

export const IconStar: React.FC<IconProps> = ({ size = 18, className, style, color = 'currentColor' }) => (
  <svg {...defaultProps(size)} className={className} style={style} fill="none" stroke={color} strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
    <polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2" />
  </svg>
);

export const IconStarFilled: React.FC<IconProps> = ({ size = 18, className, style, color = '#F59E0B' }) => (
  <svg {...defaultProps(size)} className={className} style={style} fill={color} stroke={color} strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round">
    <polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2" />
  </svg>
);

// ─── Action Icons ─────────────────────────────────────────────────────────

export const IconFolder: React.FC<IconProps> = ({ size = 18, className, style, color = 'currentColor' }) => (
  <svg {...defaultProps(size)} className={className} style={style} fill="none" stroke={color} strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
    <path d="M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2z" />
  </svg>
);

export const IconArchive: React.FC<IconProps> = ({ size = 18, className, style, color = 'currentColor' }) => (
  <svg {...defaultProps(size)} className={className} style={style} fill="none" stroke={color} strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
    <path d="M21 8v13H3V8" /><path d="M1 3h22v5H1z" />
    <line x1="10" y1="12" x2="14" y2="12" />
  </svg>
);

export const IconScan: React.FC<IconProps> = ({ size = 18, className, style, color = 'currentColor' }) => (
  <svg {...defaultProps(size)} className={className} style={style} fill="none" stroke={color} strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
    <path d="M3 7V5a2 2 0 0 1 2-2h2" /><path d="M17 3h2a2 2 0 0 1 2 2v2" />
    <path d="M21 17v2a2 2 0 0 1-2 2h-2" /><path d="M7 21H5a2 2 0 0 1-2-2v-2" />
    <circle cx="12" cy="12" r="3" />
  </svg>
);

export const IconDelete: React.FC<IconProps> = ({ size = 18, className, style, color = 'currentColor' }) => (
  <svg {...defaultProps(size)} className={className} style={style} fill="none" stroke={color} strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
    <polyline points="3 6 5 6 21 6" />
    <path d="M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6m3 0V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2" />
    <line x1="10" y1="11" x2="10" y2="17" /><line x1="14" y1="11" x2="14" y2="17" />
  </svg>
);

export const IconRefresh: React.FC<IconProps> = ({ size = 18, className, style, color = 'currentColor' }) => (
  <svg {...defaultProps(size)} className={className} style={style} fill="none" stroke={color} strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
    <polyline points="23 4 23 10 17 10" />
    <path d="M20.49 15a9 9 0 1 1-2.12-9.36L23 10" />
  </svg>
);

export const IconInfo: React.FC<IconProps> = ({ size = 18, className, style, color = 'currentColor' }) => (
  <svg {...defaultProps(size)} className={className} style={style} fill="none" stroke={color} strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
    <circle cx="12" cy="12" r="10" /><line x1="12" y1="16" x2="12" y2="12" /><line x1="12" y1="8" x2="12.01" y2="8" />
  </svg>
);

export const IconExternalLink: React.FC<IconProps> = ({ size = 18, className, style, color = 'currentColor' }) => (
  <svg {...defaultProps(size)} className={className} style={style} fill="none" stroke={color} strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
    <path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6" />
    <polyline points="15 3 21 3 21 9" /><line x1="10" y1="14" x2="21" y2="3" />
  </svg>
);

// ─── Status Icons ─────────────────────────────────────────────────────────

export const IconSuccess: React.FC<IconProps> = ({ size = 18, className, style, color = '#22C55E' }) => (
  <svg {...defaultProps(size)} className={className} style={style} fill="none" stroke={color} strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
    <path d="M22 11.08V12a10 10 0 1 1-5.93-9.14" /><polyline points="22 4 12 14.01 9 11.01" />
  </svg>
);

export const IconWarning: React.FC<IconProps> = ({ size = 18, className, style, color = '#F59E0B' }) => (
  <svg {...defaultProps(size)} className={className} style={style} fill="none" stroke={color} strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
    <path d="M10.29 3.86L1.82 18a2 2 0 0 0 1.71 3h16.94a2 2 0 0 0 1.71-3L13.71 3.86a2 2 0 0 0-3.42 0z" />
    <line x1="12" y1="9" x2="12" y2="13" /><line x1="12" y1="17" x2="12.01" y2="17" />
  </svg>
);

export const IconError: React.FC<IconProps> = ({ size = 18, className, style, color = '#EF4444' }) => (
  <svg {...defaultProps(size)} className={className} style={style} fill="none" stroke={color} strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
    <circle cx="12" cy="12" r="10" /><line x1="15" y1="9" x2="9" y2="15" /><line x1="9" y1="9" x2="15" y2="15" />
  </svg>
);

// ─── Reader Icons ─────────────────────────────────────────────────────────

export const IconFullscreen: React.FC<IconProps> = ({ size = 18, className, style, color = 'currentColor' }) => (
  <svg {...defaultProps(size)} className={className} style={style} fill="none" stroke={color} strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
    <path d="M8 3H5a2 2 0 0 0-2 2v3m18 0V5a2 2 0 0 0-2-2h-3m0 18h3a2 2 0 0 0 2-2v-3M3 16v3a2 2 0 0 0 2 2h3" />
  </svg>
);

export const IconMinimize: React.FC<IconProps> = ({ size = 18, className, style, color = 'currentColor' }) => (
  <svg {...defaultProps(size)} className={className} style={style} fill="none" stroke={color} strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
    <path d="M8 3v3a2 2 0 0 1-2 2H3m18 0h-3a2 2 0 0 1-2-2V3m0 18v-3a2 2 0 0 1 2-2h3M3 16h3a2 2 0 0 1 2 2v3" />
  </svg>
);

export const IconFocus: React.FC<IconProps> = ({ size = 18, className, style, color = 'currentColor' }) => (
  <svg {...defaultProps(size)} className={className} style={style} fill="none" stroke={color} strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
    <circle cx="12" cy="12" r="3" /><circle cx="12" cy="12" r="7" /><circle cx="12" cy="12" r="10" />
  </svg>
);

export const IconArrowLeft: React.FC<IconProps> = ({ size = 18, className, style, color = 'currentColor' }) => (
  <svg {...defaultProps(size)} className={className} style={style} fill="none" stroke={color} strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
    <line x1="19" y1="12" x2="5" y2="12" /><polyline points="12 19 5 12 12 5" />
  </svg>
);

export const IconArrowRight: React.FC<IconProps> = ({ size = 18, className, style, color = 'currentColor' }) => (
  <svg {...defaultProps(size)} className={className} style={style} fill="none" stroke={color} strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
    <line x1="5" y1="12" x2="19" y2="12" /><polyline points="12 5 19 12 12 19" />
  </svg>
);

export const IconChevronRight: React.FC<IconProps> = ({ size = 18, className, style, color = 'currentColor' }) => (
  <svg {...defaultProps(size)} className={className} style={style} fill="none" stroke={color} strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
    <polyline points="9 18 15 12 9 6" />
  </svg>
);

export const IconChevronLeft: React.FC<IconProps> = ({ size = 18, className, style, color = 'currentColor' }) => (
  <svg {...defaultProps(size)} className={className} style={style} fill="none" stroke={color} strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
    <polyline points="15 18 9 12 15 6" />
  </svg>
);

// ─── Misc Icons ──────────────────────────────────────────────────────────

export const IconBookOpen: React.FC<IconProps> = ({ size = 18, className, style, color = 'currentColor' }) => (
  <svg {...defaultProps(size)} className={className} style={style} fill="none" stroke={color} strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
    <path d="M2 3h6a4 4 0 0 1 4 4v14a3 3 0 0 0-3-3H2z" /><path d="M22 3h-6a4 4 0 0 0-4 4v14a3 3 0 0 1 3-3h7z" />
  </svg>
);

export const IconBook: React.FC<IconProps> = ({ size = 18, className, style, color = 'currentColor' }) => (
  <svg {...defaultProps(size)} className={className} style={style} fill="none" stroke={color} strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
    <path d="M4 19.5A2.5 2.5 0 0 1 6.5 17H20" /><path d="M6.5 2H20v20H6.5A2.5 2.5 0 0 1 4 19.5v-15A2.5 2.5 0 0 1 6.5 2z" />
  </svg>
);

export const IconMoreHorizontal: React.FC<IconProps> = ({ size = 18, className, style, color = 'currentColor' }) => (
  <svg {...defaultProps(size)} className={className} style={style} fill="none" stroke={color} strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
    <circle cx="12" cy="12" r="1" /><circle cx="19" cy="12" r="1" /><circle cx="5" cy="12" r="1" />
  </svg>
);

export const IconHash: React.FC<IconProps> = ({ size = 18, className, style, color = 'currentColor' }) => (
  <svg {...defaultProps(size)} className={className} style={style} fill="none" stroke={color} strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
    <line x1="4" y1="9" x2="20" y2="9" /><line x1="4" y1="15" x2="20" y2="15" />
    <line x1="10" y1="3" x2="8" y2="21" /><line x1="16" y1="3" x2="14" y2="21" />
  </svg>
);

export const IconList: React.FC<IconProps> = ({ size = 18, className, style, color = 'currentColor' }) => (
  <svg {...defaultProps(size)} className={className} style={style} fill="none" stroke={color} strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
    <line x1="8" y1="6" x2="21" y2="6" /><line x1="8" y1="12" x2="21" y2="12" /><line x1="8" y1="18" x2="21" y2="18" />
    <line x1="3" y1="6" x2="3.01" y2="6" /><line x1="3" y1="12" x2="3.01" y2="12" /><line x1="3" y1="18" x2="3.01" y2="18" />
  </svg>
);

export const IconGrid: React.FC<IconProps> = ({ size = 18, className, style, color = 'currentColor' }) => (
  <svg {...defaultProps(size)} className={className} style={style} fill="none" stroke={color} strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
    <rect x="3" y="3" width="7" height="7" /><rect x="14" y="3" width="7" height="7" />
    <rect x="14" y="14" width="7" height="7" /><rect x="3" y="14" width="7" height="7" />
  </svg>
);

// ─── Export alias for common usage ────────────────────────────────────────

export const IconMap = {
  library: IconLibrary,
  reading: IconContinueReading,
  bookmark: IconBookmark,
  batch: IconBatch,
  search: IconSearch,
  settings: IconSettings,
  close: IconClose,
  check: IconCheck,
  star: IconStar,
  starFilled: IconStarFilled,
  folder: IconFolder,
  archive: IconArchive,
  scan: IconScan,
  delete: IconDelete,
  refresh: IconRefresh,
  info: IconInfo,
  externalLink: IconExternalLink,
  success: IconSuccess,
  warning: IconWarning,
  error: IconError,
  fullscreen: IconFullscreen,
  minimize: IconMinimize,
  focus: IconFocus,
  arrowLeft: IconArrowLeft,
  arrowRight: IconArrowRight,
  chevronRight: IconChevronRight,
  chevronLeft: IconChevronLeft,
  bookOpen: IconBookOpen,
  book: IconBook,
  moreHorizontal: IconMoreHorizontal,
  hash: IconHash,
  list: IconList,
  grid: IconGrid,
};
