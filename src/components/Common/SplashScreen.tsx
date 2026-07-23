import React, { useEffect, useState } from 'react';

interface SplashScreenProps {
  onFinish: () => void;
  minDuration?: number;
}

export const SplashScreen: React.FC<SplashScreenProps> = ({
  onFinish,
  minDuration = 1800,
}) => {
  const [progress, setProgress] = useState(0);
  const [opacity, setOpacity] = useState(1);

  useEffect(() => {
    const startTime = Date.now();

    const progressInterval = setInterval(() => {
      const elapsed = Date.now() - startTime;
      const pct = Math.min((elapsed / minDuration) * 100, 100);
      setProgress(pct);
    }, 16);

    const finishTimeout = setTimeout(() => {
      clearInterval(progressInterval);
      setProgress(100);
      setTimeout(() => {
        setOpacity(0);
        setTimeout(onFinish, 400);
      }, 300);
    }, minDuration);

    return () => {
      clearInterval(progressInterval);
      clearTimeout(finishTimeout);
    };
  }, [onFinish, minDuration]);

  return (
    <div
      style={{
        position: 'fixed',
        top: 0,
        left: 0,
        right: 0,
        bottom: 0,
        display: 'flex',
        flexDirection: 'column',
        alignItems: 'center',
        justifyContent: 'center',
        background: '#0F172A',
        zIndex: 9999,
        opacity: opacity,
        transition: 'opacity 0.4s ease',
        fontFamily: "'Inter', -apple-system, BlinkMacSystemFont, 'Segoe UI', system-ui, sans-serif",
      }}
    >
      {/* ── Official Komik AI Logo ── */}
      <svg width="140" height="140" viewBox="0 0 1024 1024" fill="none" style={{ marginBottom: 36 }}>
        <defs>
          <linearGradient id="splashBg" x1="0" y1="0" x2="1024" y2="1024">
            <stop offset="0%" stopColor="#1E293B"/>
            <stop offset="100%" stopColor="#0F172A"/>
          </linearGradient>
          <linearGradient id="splashPrimary" x1="0" y1="0" x2="1024" y2="1024">
            <stop offset="0%" stopColor="#2563EB"/>
            <stop offset="100%" stopColor="#1D4ED8"/>
          </linearGradient>
          <linearGradient id="splashAccent" x1="0" y1="0" x2="1024" y2="1024">
            <stop offset="0%" stopColor="#06B6D4"/>
            <stop offset="100%" stopColor="#0891B2"/>
          </linearGradient>
          <linearGradient id="splashRobot" x1="0" y1="0" x2="200" y2="200">
            <stop offset="0%" stopColor="#06B6D4"/>
            <stop offset="100%" stopColor="#2563EB"/>
          </linearGradient>
          <filter id="splashGlow">
            <feGaussianBlur stdDeviation="6" result="blur"/>
            <feMerge><feMergeNode in="blur"/><feMergeNode in="SourceGraphic"/></feMerge>
          </filter>
          <filter id="splashShadow">
            <feDropShadow dx="0" dy="4" stdDeviation="12" floodColor="#2563EB" floodOpacity="0.25"/>
          </filter>
        </defs>
        {/* Background squircle */}
        <rect x="32" y="32" width="960" height="960" rx="200" fill="url(#splashBg)"/>
        <rect x="42" y="42" width="940" height="940" rx="192" stroke="url(#splashAccent)" strokeWidth="1.5" opacity="0.15"/>
        {/* Open book */}
        <g transform="translate(362, 640)" filter="url(#splashShadow)">
          <rect x="0" y="0" width="300" height="200" rx="16" fill="url(#splashPrimary)" opacity="0.15"/>
          <line x1="150" y1="0" x2="150" y2="200" stroke="#2563EB" strokeWidth="2" opacity="0.35"/>
          <rect x="20" y="20" width="110" height="6" rx="3" fill="#2563EB" opacity="0.4"/>
          <rect x="20" y="36" width="85" height="6" rx="3" fill="#2563EB" opacity="0.25"/>
          <rect x="20" y="52" width="100" height="6" rx="3" fill="#2563EB" opacity="0.4"/>
          <rect x="20" y="68" width="70" height="6" rx="3" fill="#2563EB" opacity="0.25"/>
          <rect x="20" y="84" width="95" height="6" rx="3" fill="#2563EB" opacity="0.4"/>
          <rect x="170" y="20" width="110" height="6" rx="3" fill="#06B6D4" opacity="0.4"/>
          <rect x="170" y="36" width="85" height="6" rx="3" fill="#06B6D4" opacity="0.25"/>
          <rect x="170" y="52" width="100" height="6" rx="3" fill="#06B6D4" opacity="0.4"/>
          <rect x="170" y="68" width="70" height="6" rx="3" fill="#06B6D4" opacity="0.25"/>
          <rect x="170" y="84" width="95" height="6" rx="3" fill="#06B6D4" opacity="0.4"/>
        </g>
        {/* Speech bubble */}
        <g filter="url(#splashGlow)">
          <path d="M512 760 C360 760 248 668 248 552 C248 436 360 344 512 344 C664 344 776 436 776 552 C776 616 736 672 676 708 L698 782 L626 750 C592 758 552 760 512 760Z"
            fill="url(#splashPrimary)" fillOpacity="0.08" stroke="url(#splashPrimary)" strokeWidth="3"/>
          <path d="M512 730 C378 730 280 648 280 548 C280 448 378 366 512 366 C646 366 744 448 744 548 C744 604 708 652 656 682 L674 744 L614 718 C582 726 548 730 512 730Z"
            fill="none" stroke="url(#splashAccent)" strokeWidth="1" opacity="0.3"/>
        </g>
        {/* AI text */}
        <text x="512" y="540" textAnchor="middle" dominantBaseline="central"
          fontFamily="Inter, system-ui, sans-serif" fontSize="216" fontWeight="800" letterSpacing="8"
          fill="url(#splashAccent)" filter="url(#splashGlow)">AI</text>
        {/* Robot mascot */}
        <g transform="translate(680, 340)" filter="url(#splashShadow)">
          <rect x="0" y="6" width="60" height="50" rx="12" fill="url(#splashRobot)" opacity="0.9"/>
          <line x1="30" y1="0" x2="30" y2="12" stroke="#06B6D4" strokeWidth="2.5" strokeLinecap="round"/>
          <circle cx="30" cy="0" r="5" fill="#06B6D4" opacity="0.8"/>
          <circle cx="18" cy="24" r="5" fill="#0F172A" opacity="0.8"/>
          <circle cx="42" cy="24" r="5" fill="#0F172A" opacity="0.8"/>
          <circle cx="18" cy="24" r="2.5" fill="#06B6D4"/>
          <circle cx="42" cy="24" r="2.5" fill="#06B6D4"/>
          <path d="M18 38 Q30 46 42 38" stroke="#0F172A" strokeWidth="2" fill="none" strokeLinecap="round" opacity="0.6"/>
          <rect x="-8" y="16" width="10" height="20" rx="5" fill="#2563EB" opacity="0.6"/>
          <rect x="58" y="16" width="10" height="20" rx="5" fill="#2563EB" opacity="0.6"/>
          <rect x="6" y="56" width="48" height="30" rx="8" fill="url(#splashRobot)" opacity="0.7"/>
          <rect x="16" y="62" width="28" height="18" rx="4" fill="#0F172A" opacity="0.5"/>
          <text x="30" y="74" textAnchor="middle" dominantBaseline="central"
            fontFamily="monospace" fontSize="8" fill="#06B6D4" opacity="0.9">AI</text>
          <rect x="-16" y="60" width="22" height="8" rx="4" fill="#2563EB" opacity="0.5"/>
          <rect x="54" y="60" width="22" height="8" rx="4" fill="#2563EB" opacity="0.5"/>
        </g>
        {/* Sparkle */}
        <g transform="translate(180, 200)" opacity="0.6">
          <path d="M0 -18 L4.5 -4.5 L18 0 L4.5 4.5 L0 18 L-4.5 4.5 L-18 0 L-4.5 -4.5Z" fill="#06B6D4"/>
        </g>
      </svg>

      {/* App Name */}
      <h1
        style={{
          fontSize: 28,
          fontWeight: 700,
          color: '#F1F5F9',
          margin: 0,
          letterSpacing: 6,
          textTransform: 'uppercase',
        }}
      >
        Komik AI
      </h1>

      {/* Tagline */}
      <p
        style={{
          fontSize: 13,
          color: '#64748B',
          margin: '8px 0 48px',
          fontWeight: 400,
          letterSpacing: 1,
        }}
      >
        Read Smarter with AI
      </p>

      {/* Loading Bar */}
      <div
        style={{
          width: 200,
          height: 3,
          background: 'rgba(255, 255, 255, 0.06)',
          borderRadius: 2,
          overflow: 'hidden',
        }}
      >
        <div
          style={{
            width: `${progress}%`,
            height: '100%',
            background: 'linear-gradient(90deg, #2563EB, #06B6D4)',
            borderRadius: 2,
            transition: 'width 0.1s linear',
          }}
        />
      </div>

      {/* Version */}
      <span
        style={{
          position: 'absolute',
          bottom: 32,
          fontSize: 11,
          color: '#475569',
          letterSpacing: 0.5,
        }}
      >
        v1.0.0
      </span>
    </div>
  );
};
