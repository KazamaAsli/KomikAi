import React from 'react';
import { IconLibrary, IconContinueReading, IconBookmark, IconBatch, IconSearch, IconSettings } from '../Common/Icons';

interface NavItem {
  id: string;
  label: string;
  icon: React.ReactNode;
}

const navItems: NavItem[] = [
  { id: 'library', label: 'Library', icon: <IconLibrary size={18} /> },
  { id: 'continue-reading', label: 'Continue Reading', icon: <IconContinueReading size={18} /> },
  { id: 'bookmarks', label: 'Bookmarks', icon: <IconBookmark size={18} /> },
  { id: 'batch', label: 'Batch Manager', icon: <IconBatch size={18} /> },
  { id: 'search', label: 'Search', icon: <IconSearch size={18} /> },
  { id: 'settings', label: 'Settings', icon: <IconSettings size={18} /> },
];

interface SidebarProps {
  activeView: string;
  onViewChange: (view: string) => void;
  collapsed?: boolean;
}

/* ── Official Komik AI Logo ───────────────────────────────────────── */
const LogoIcon: React.FC = () => (
  <svg width="30" height="30" viewBox="0 0 1024 1024" fill="none" style={{ flexShrink: 0 }}>
    <defs>
      <linearGradient id="logoBg" x1="0" y1="0" x2="1024" y2="1024">
        <stop offset="0%" stopColor="#1E293B"/>
        <stop offset="100%" stopColor="#0F172A"/>
      </linearGradient>
      <linearGradient id="logoAccent" x1="0" y1="0" x2="1024" y2="1024">
        <stop offset="0%" stopColor="#06B6D4"/>
        <stop offset="100%" stopColor="#0891B2"/>
      </linearGradient>
      <linearGradient id="logoPrimary" x1="0" y1="0" x2="1024" y2="1024">
        <stop offset="0%" stopColor="#2563EB"/>
        <stop offset="100%" stopColor="#1D4ED8"/>
      </linearGradient>
    </defs>
    {/* Squircle bg */}
    <rect x="32" y="32" width="960" height="960" rx="200" fill="url(#logoBg)"/>
    <rect x="42" y="42" width="940" height="940" rx="192" stroke="url(#logoAccent)" strokeWidth="1.5" opacity="0.2"/>
    {/* Speech bubble */}
    <path d="M512 760 C360 760 248 668 248 552 C248 436 360 344 512 344 C664 344 776 436 776 552 C776 616 736 672 676 708 L698 782 L626 750 C592 758 552 760 512 760Z"
      fill="url(#logoPrimary)" fillOpacity="0.10" stroke="url(#logoPrimary)" strokeWidth="3"/>
    {/* AI text */}
    <text x="512" y="540" textAnchor="middle" dominantBaseline="central"
      fontFamily="Inter, system-ui, sans-serif" fontSize="216" fontWeight="800" letterSpacing="8"
      fill="url(#logoAccent)" opacity="0.75">AI</text>
    {/* Robot mascot */}
    <g transform="translate(680, 340)" opacity="0.7">
      <rect x="0" y="6" width="60" height="50" rx="12" fill="url(#logoAccent)" opacity="0.8"/>
      <circle cx="18" cy="24" r="5" fill="#0F172A"/>
      <circle cx="42" cy="24" r="5" fill="#0F172A"/>
      <circle cx="18" cy="24" r="2.5" fill="#06B6D4"/>
      <circle cx="42" cy="24" r="2.5" fill="#06B6D4"/>
      <path d="M18 38 Q30 46 42 38" stroke="#0F172A" strokeWidth="2" fill="none" strokeLinecap="round" opacity="0.5"/>
      <rect x="6" y="56" width="48" height="30" rx="8" fill="url(#logoAccent)" opacity="0.6"/>
    </g>
  </svg>
);

export const Sidebar: React.FC<SidebarProps> = ({
  activeView,
  onViewChange,
  collapsed = false,
}) => {
  return (
    <nav
      style={{
        width: collapsed ? 64 : 240,
        height: '100%',
        background: 'var(--bg-sidebar)',
        borderRight: '1px solid var(--border-color)',
        display: 'flex',
        flexDirection: 'column',
        transition: 'width 0.25s cubic-bezier(0.4, 0, 0.2, 1)',
        overflow: 'hidden',
        flexShrink: 0,
        zIndex: 'var(--z-sidebar, 100)',
      }}
    >
      {/* App Logo & Title */}
      <div
        style={{
          padding: collapsed ? '16px 0' : '14px 18px',
          borderBottom: '1px solid var(--border-color)',
          display: 'flex',
          alignItems: 'center',
          justifyContent: collapsed ? 'center' : 'flex-start',
          gap: 10,
        }}
      >
        <LogoIcon />
        {!collapsed && (
          <div>
            <h1 style={{
              fontSize: 16,
              fontWeight: 700,
              margin: 0,
              color: 'var(--text-primary)',
              letterSpacing: '-0.3px',
              lineHeight: 1.2,
            }}>
              Komik AI
            </h1>
            <span style={{
              fontSize: 9,
              color: 'var(--text-muted)',
              fontWeight: 500,
              letterSpacing: '0.5px',
              textTransform: 'uppercase',
            }}>
              Read Smarter with AI
            </span>
          </div>
        )}
      </div>

      {/* Navigation Items */}
      <div style={{
        flex: 1,
        padding: '6px 0',
        display: 'flex',
        flexDirection: 'column',
        gap: 1,
      }}>
        {navItems.map((item) => (
          <button
            key={item.id}
            onClick={() => onViewChange(item.id)}
            style={{
              display: 'flex',
              alignItems: 'center',
              gap: 12,
              padding: collapsed ? '10px 0' : '8px 18px',
              border: 'none',
              background: activeView === item.id
                ? 'var(--brand-primary-bg, rgba(37, 99, 235, 0.1))'
                : 'transparent',
              color: activeView === item.id
                ? 'var(--brand-primary-light, #3B82F6)'
                : 'var(--text-secondary, #94A3B8)',
              cursor: 'pointer',
              fontSize: 14,
              fontWeight: activeView === item.id ? 600 : 400,
              justifyContent: collapsed ? 'center' : 'flex-start',
              width: '100%',
              transition: 'all 0.15s ease',
              borderRadius: 0,
              position: 'relative',
              textAlign: 'left',
              lineHeight: 1.3,
            }}
            title={item.label}
            onMouseEnter={(e) => {
              if (!activeView || activeView !== item.id) {
                e.currentTarget.style.background = 'var(--bg-hover, #263548)';
              }
            }}
            onMouseLeave={(e) => {
              if (activeView !== item.id) {
                e.currentTarget.style.background = 'transparent';
              }
            }}
          >
            <span style={{ display: 'flex', flexShrink: 0, opacity: activeView === item.id ? 1 : 0.6 }}>{item.icon}</span>
            {!collapsed && <span>{item.label}</span>}
            {activeView === item.id && (
              <div
                style={{
                  position: 'absolute',
                  left: 0,
                  top: 4,
                  bottom: 4,
                  width: 3,
                  background: 'var(--brand-primary, #2563EB)',
                  borderRadius: '0 2px 2px 0',
                  boxShadow: '0 0 8px rgba(37, 99, 235, 0.4)',
                }}
              />
            )}
          </button>
        ))}
      </div>

      {/* Bottom section */}
      <div
        style={{
          padding: collapsed ? '10px 0' : '10px 18px',
          borderTop: '1px solid var(--border-color)',
          display: 'flex',
          alignItems: 'center',
          justifyContent: collapsed ? 'center' : 'flex-start',
          gap: 6,
        }}
      >
        <div style={{
          width: 6,
          height: 6,
          borderRadius: '50%',
          background: '#22C55E',
          flexShrink: 0,
          boxShadow: '0 0 6px rgba(34, 197, 94, 0.4)',
        }} />
        {!collapsed && (
          <span style={{ fontSize: 11, color: 'var(--text-muted)' }}>
            Komik AI v1.0.0
          </span>
        )}
      </div>
    </nav>
  );
};
