import React from 'react';

interface AboutDialogProps {
  onClose: () => void;
}

export const AboutDialog: React.FC<AboutDialogProps> = ({ onClose }) => {
  return (
    <div
      className="reader-modal-overlay"
      onClick={onClose}
      style={{ zIndex: 1000 }}
    >
      <div
        className="reader-modal"
        onClick={(e) => e.stopPropagation()}
        style={{
          minWidth: 380,
          maxWidth: 420,
          textAlign: 'center',
          padding: 32,
        }}
      >
        {/* Official Komik AI Logo */}
        <svg
          width="96"
          height="96"
          viewBox="0 0 1024 1024"
          fill="none"
          style={{ marginBottom: 16 }}
        >
          <defs>
            <linearGradient id="aboutBg" x1="0" y1="0" x2="1024" y2="1024">
              <stop offset="0%" stopColor="#1E293B"/>
              <stop offset="100%" stopColor="#0F172A"/>
            </linearGradient>
            <linearGradient id="aboutPrimary" x1="0" y1="0" x2="1024" y2="1024">
              <stop offset="0%" stopColor="#2563EB"/>
              <stop offset="100%" stopColor="#1D4ED8"/>
            </linearGradient>
            <linearGradient id="aboutAccent" x1="0" y1="0" x2="1024" y2="1024">
              <stop offset="0%" stopColor="#06B6D4"/>
              <stop offset="100%" stopColor="#0891B2"/>
            </linearGradient>
            <linearGradient id="aboutRobot" x1="0" y1="0" x2="200" y2="200">
              <stop offset="0%" stopColor="#06B6D4"/>
              <stop offset="100%" stopColor="#2563EB"/>
            </linearGradient>
          </defs>
          <rect x="32" y="32" width="960" height="960" rx="200" fill="url(#aboutBg)"/>
          <rect x="42" y="42" width="940" height="940" rx="192" stroke="url(#aboutAccent)" strokeWidth="1.5" opacity="0.15"/>
          <g transform="translate(362, 640)">
            <rect x="0" y="0" width="300" height="200" rx="16" fill="url(#aboutPrimary)" opacity="0.15"/>
            <line x1="150" y1="0" x2="150" y2="200" stroke="#2563EB" strokeWidth="2" opacity="0.35"/>
          </g>
          <path d="M512 760 C360 760 248 668 248 552 C248 436 360 344 512 344 C664 344 776 436 776 552 C776 616 736 672 676 708 L698 782 L626 750 C592 758 552 760 512 760Z"
            fill="url(#aboutPrimary)" fillOpacity="0.08" stroke="url(#aboutPrimary)" strokeWidth="3"/>
          <text x="512" y="540" textAnchor="middle" dominantBaseline="central"
            fontFamily="Inter, system-ui, sans-serif" fontSize="216" fontWeight="800" letterSpacing="8"
            fill="url(#aboutAccent)">AI</text>
          <g transform="translate(680, 340)" opacity="0.7">
            <rect x="0" y="6" width="60" height="50" rx="12" fill="url(#aboutRobot)" opacity="0.85"/>
            <circle cx="18" cy="24" r="5" fill="#0F172A" opacity="0.8"/>
            <circle cx="42" cy="24" r="5" fill="#0F172A" opacity="0.8"/>
            <circle cx="18" cy="24" r="2.5" fill="#06B6D4"/>
            <circle cx="42" cy="24" r="2.5" fill="#06B6D4"/>
            <rect x="6" y="56" width="48" height="30" rx="8" fill="url(#aboutRobot)" opacity="0.65"/>
          </g>
        </svg>

        <h2
          style={{
            fontSize: 22,
            fontWeight: 700,
            color: 'var(--text-primary)',
            margin: '0 0 4px',
            letterSpacing: 2,
          }}
        >
          Komik AI
        </h2>

        <p
          style={{
            fontSize: 13,
            color: 'var(--text-muted)',
            margin: '0 0 20px',
          }}
        >
          Read Smarter with AI
        </p>

        {/* Info cards */}
        <div
          style={{
            display: 'flex',
            flexDirection: 'column',
            gap: 8,
            marginBottom: 24,
            textAlign: 'left',
          }}
        >
          <AboutRow label="Version" value="1.0.0" />
          <AboutRow label="Build" value="2026.07.26" />
          <AboutRow label="Engine" value="Tauri 2 + React 19" />
          <AboutRow label="License" value="MIT" />
        </div>

        {/* Description */}
        <p
          style={{
            fontSize: 13,
            color: 'var(--text-secondary)',
            lineHeight: 1.6,
            margin: '0 0 24px',
          }}
        >
          A modern, AI-powered comic reader with intelligent translation,
          OCR text recognition, and automatic bubble detection.
        </p>

        {/* Footer */}
        <div
          style={{
            borderTop: '1px solid var(--border-color)',
            paddingTop: 16,
            display: 'flex',
            justifyContent: 'space-between',
            alignItems: 'center',
          }}
        >
          <span style={{ fontSize: 11, color: 'var(--text-muted)' }}>
            © 2026 Komik AI ·{' '}
            <a
              href="#"
              onClick={(e) => { e.preventDefault(); }}
              style={{ color: 'var(--brand-primary)', textDecoration: 'none', cursor: 'default' }}
              title="github.com/KazamaAsli/KomikAi"
            >
              GitHub
            </a>
          </span>
          <button className="reader-btn reader-btn-primary" onClick={onClose}>
            Close
          </button>
        </div>
      </div>
    </div>
  );
};

const AboutRow: React.FC<{ label: string; value: string }> = ({ label, value }) => (
  <div
    style={{
      display: 'flex',
      justifyContent: 'space-between',
      alignItems: 'center',
      padding: '6px 12px',
      background: 'var(--bg-secondary)',
      borderRadius: 6,
    }}
  >
    <span style={{ fontSize: 12, color: 'var(--text-muted)' }}>{label}</span>
    <span style={{ fontSize: 12, color: 'var(--text-primary)', fontWeight: 600 }}>
      {value}
    </span>
  </div>
);
