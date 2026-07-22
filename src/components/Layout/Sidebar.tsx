import React from 'react';

interface NavItem {
  id: string;
  label: string;
  icon: string;
}

const navItems: NavItem[] = [
  { id: 'library', label: 'Library', icon: '📚' },
  { id: 'continue-reading', label: 'Continue Reading', icon: '📖' },
  { id: 'bookmarks', label: 'Bookmarks', icon: '🔖' },
  { id: 'batch', label: 'Batch Manager', icon: '⚡' },
  { id: 'search', label: 'Search', icon: '🔍' },
  { id: 'settings', label: 'Settings', icon: '⚙️' },
];

interface SidebarProps {
  activeView: string;
  onViewChange: (view: string) => void;
  collapsed?: boolean;
}

export const Sidebar: React.FC<SidebarProps> = ({
  activeView,
  onViewChange,
  collapsed = false,
}) => {
  return (
    <nav
      style={{
        width: collapsed ? 60 : 240,
        height: '100%',
        background: 'var(--bg-sidebar, #1a1a2e)',
        borderRight: '1px solid var(--border-color, #2a2a3e)',
        display: 'flex',
        flexDirection: 'column',
        transition: 'width 0.2s ease',
        overflow: 'hidden',
        flexShrink: 0,
      }}
    >
      {/* App Title */}
      <div
        style={{
          padding: collapsed ? '16px 0' : '16px 20px',
          borderBottom: '1px solid var(--border-color, #2a2a3e)',
          textAlign: collapsed ? 'center' : 'left',
        }}
      >
        {collapsed ? (
          <span style={{ fontSize: 24 }}>📘</span>
        ) : (
          <h1 style={{
            fontSize: 18,
            fontWeight: 700,
            margin: 0,
            color: 'var(--text-primary)',
          }}>
            Comic Reader
          </h1>
        )}
      </div>

      {/* Navigation Items */}
      <div style={{
        flex: 1,
        padding: '8px 0',
        display: 'flex',
        flexDirection: 'column',
        gap: 2,
      }}>
        {navItems.map((item) => (
          <button
            key={item.id}
            onClick={() => onViewChange(item.id)}
            style={{
              display: 'flex',
              alignItems: 'center',
              gap: 12,
              padding: collapsed ? '12px 0' : '10px 20px',
              border: 'none',
              background: activeView === item.id
                ? 'var(--accent-bg, rgba(100, 108, 255, 0.1))'
                : 'transparent',
              color: activeView === item.id
                ? 'var(--accent-color, #646cff)'
                : 'var(--text-secondary, #888)',
              cursor: 'pointer',
              fontSize: 14,
              fontWeight: activeView === item.id ? 600 : 400,
              justifyContent: collapsed ? 'center' : 'flex-start',
              width: '100%',
              transition: 'all 0.15s ease',
              borderRadius: 0,
              position: 'relative',
            }}
            title={item.label}
          >
            <span style={{ fontSize: 18, flexShrink: 0 }}>{item.icon}</span>
            {!collapsed && <span>{item.label}</span>}
            {activeView === item.id && (
              <div
                style={{
                  position: 'absolute',
                  left: 0,
                  top: 4,
                  bottom: 4,
                  width: 3,
                  background: 'var(--accent-color, #646cff)',
                  borderRadius: '0 2px 2px 0',
                }}
              />
            )}
          </button>
        ))}
      </div>

      {/* Bottom section */}
      <div
        style={{
          padding: collapsed ? '12px 0' : '12px 20px',
          borderTop: '1px solid var(--border-color, #2a2a3e)',
          textAlign: collapsed ? 'center' : 'left',
        }}
      >
        <span style={{ fontSize: 12, color: 'var(--text-secondary)' }}>
          {collapsed ? 'v1' : 'Komik AI v0.1.0'}
        </span>
      </div>
    </nav>
  );
};
