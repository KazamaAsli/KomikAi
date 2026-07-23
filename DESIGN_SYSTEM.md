# 🎨 Komik AI — Design System

> **Version:** 1.0.0  
> **Last Updated:** July 2026  
> **Framework:** React + TypeScript + CSS Custom Properties

---

## Table of Contents

1. [Design Tokens](#design-tokens)
2. [Colors](#colors)
3. [Typography](#typography)
4. [Spacing](#spacing)
5. [Border Radius](#border-radius)
6. [Shadows & Elevation](#shadows--elevation)
7. [Transitions & Animations](#transitions--animations)
8. [Z-Index Scale](#z-index-scale)
9. [Layout](#layout)
10. [Component Styles](#component-styles)
11. [Accessibility](#accessibility)
12. [Usage Guidelines](#usage-guidelines)

---

## Design Tokens

All design tokens are defined as CSS custom properties in `src/styles/variables.css`.

### Naming Convention

```
--{category}-{property}-{variant}
```

Examples:
- `--brand-primary` — Primary brand color
- `--bg-card` — Card background
- --shadow-md — Medium shadow
- --space-4 — Spacing unit 4 (16px)
- --radius-lg — Large border radius
- --transition-fast — Fast transition timing

---

## Colors

### Brand Colors
| Token | Value | Usage |
|-------|-------|-------|
| `--brand-primary` | `#2563EB` | Primary actions, links, active states |
| `--brand-primary-dark` | `#1D4ED8` | Hover states |
| `--brand-primary-light` | `#3B82F6` | Light backgrounds, highlights |
| `--brand-accent` | `#06B6D4` | AI elements, accent highlights |
| `--brand-accent-dark` | `#0891B2` | Accent hover states |
| `--brand-accent-light` | `#22D3EE` | Light accent backgrounds |

### Semantic Colors
| Token | Value | Usage |
|-------|-------|-------|
| `--color-success` | `#22C55E` | Success states |
| `--color-warning` | `#F59E0B` | Warnings |
| `--color-danger` | `#EF4444` | Errors, destructive actions |
| `--color-info` | `#3B82F6` | Informational elements |

### Background Tokens (Dark Theme)
| Token | Value | Usage |
|-------|-------|-------|
| `--bg-primary` | `#111827` | Main background |
| `--bg-secondary` | `#1F2937` | Cards, panels |
| `--bg-sidebar` | `#0F172A` | Sidebar background |
| `--bg-card` | `#1E293B` | Card surfaces |
| `--bg-card-hover` | `#263548` | Card hover state |
| `--bg-hover` | `#263548` | General hover state |
| `--bg-elevated` | `#243044` | Elevated surfaces |
| `--bg-modal` | `#1E293B` | Modal surfaces |
| `--bg-overlay` | `rgba(0,0,0,0.6)` | Overlay backgrounds |
| `--bg-skeleton` | `rgba(255,255,255,0.04)` | Skeleton base |
| `--bg-skeleton-shine` | `rgba(255,255,255,0.08)` | Skeleton highlight |

### Text Tokens
| Token | Value | Usage |
|-------|-------|-------|
| `--text-primary` | `#F1F5F9` | Main text |
| `--text-secondary` | `#94A3B8` | Secondary text |
| `--text-muted` | `#64748B` | Muted/disabled text |
| `--text-inverse` | `#0F172A` | Text on light backgrounds |
| `--text-link` | `#60A5FA` | Link text |

### Border Tokens
| Token | Value | Usage |
|-------|-------|-------|
| `--border-color` | `#334155` | Default borders |
| `--border-light` | `#1E293B` | Lighter borders |
| `--border-focus` | `#2563EB` | Focus ring border |
| `--border-muted` | `#475569` | Subtle borders |

---

## Typography

### Font Family
```css
--font-family: 'Inter', -apple-system, BlinkMacSystemFont, 'Segoe UI', 
  Roboto, Oxygen, Ubuntu, Cantarell, 'Helvetica Neue', 'Noto Sans', sans-serif;
--font-mono: 'JetBrains Mono', 'Fira Code', 'Cascadia Code', 'Consolas', monospace;
```

### Font Weights
| Token | Value | Usage |
|-------|-------|-------|
| `--font-weight-normal` | 400 | Body text |
| `--font-weight-medium` | 500 | Buttons, labels |
| `--font-weight-semibold` | 600 | Section titles |
| `--font-weight-bold` | 700 | Headings |
| `--font-weight-extrabold` | 800 | Logo text |

### Type Scale
| Token | Value (rem) | Usage |
|-------|-------------|-------|
| `--text-xs` | 0.75rem (12px) | Labels, metadata |
| `--text-sm` | 0.875rem (14px) | UI text, buttons |
| `--text-base` | 1rem (16px) | Body text |
| `--text-lg` | 1.125rem (18px) | Large text |
| `--text-xl` | 1.25rem (20px) | Subtitles |
| `--text-2xl` | 1.5rem (24px) | Section headers |
| `--text-3xl` | 1.875rem (30px) | Page headers |
| `--text-4xl` | 2.25rem (36px) | Display text |

---

## Spacing

| Token | Value | Usage |
|-------|-------|-------|
| `--space-1` | 4px | Micro spacing |
| `--space-2` | 8px | Tight spacing |
| `--space-3` | 12px | Compact spacing |
| `--space-4` | 16px | Standard spacing |
| `--space-5` | 20px | Medium spacing |
| `--space-6` | 24px | Large spacing |
| `--space-8` | 32px | Section spacing |
| `--space-10` | 40px | Wide spacing |
| `--space-12` | 48px | Extra wide |
| `--space-16` | 64px | Page sections |
| `--space-20` | 80px | Large sections |

Legacy aliases: `--spacing-xs`, `--spacing-sm`, `--spacing-md`, `--spacing-lg`, `--spacing-xl`

---

## Border Radius

| Token | Value | Usage |
|-------|-------|-------|
| `--radius-xs` | 2px | Badges, small elements |
| `--radius-sm` | 4px | Small buttons, inputs |
| `--radius-md` | 8px | Default, cards |
| `--radius-lg` | 12px | Cards, dialogs |
| `--radius-xl` | 16px | Modals, large surfaces |
| `--radius-2xl` | 20px | Extra large surfaces |
| `--radius-full` | 9999px | Pills, badges |

---

## Shadows & Elevation

### Shadow Scale
| Token | Value | Elevation |
|-------|-------|-----------|
| `--shadow-xs` | 0 1px 2px rgba(0,0,0,0.3) | 0 |
| `--shadow-sm` | 0 1px 3px rgba(0,0,0,0.4) | 1 |
| `--shadow-md` | 0 4px 12px rgba(0,0,0,0.5) | 2 |
| `--shadow-lg` | 0 8px 24px rgba(0,0,0,0.6) | 3 |
| `--shadow-xl` | 0 16px 48px rgba(0,0,0,0.7) | 4 |
| `--shadow-2xl` | 0 24px 64px rgba(0,0,0,0.8) | 5 |

### Glow Shadows
| Token | Value |
|-------|-------|
| `--shadow-glow-primary` | 0 0 16px rgba(37, 99, 235, 0.3) |
| `--shadow-glow-accent` | 0 0 16px rgba(6, 182, 212, 0.3) |
| `--shadow-glow-success` | 0 0 12px rgba(34, 197, 94, 0.3) |
| `--shadow-glow-danger` | 0 0 12px rgba(239, 68, 68, 0.3) |

### Elevation System
| Token | Value | Use Case |
|-------|-------|----------|
| `--elevation-0` | 0 0 0 0 transparent | Default |
| `--elevation-1` | 0 1px 3px + 0 1px 2px | Hovered items |
| `--elevation-2` | 0 4px 8px + 0 2px 4px | Cards |
| `--elevation-3` | 0 8px 16px + 0 4px 8px | Raised cards, menus |
| `--elevation-4` | 0 16px 32px + 0 6px 16px | Modals, dialogs |
| `--elevation-5` | 0 24px 48px + 0 8px 24px | Top modals |

---

## Transitions & Animations

### Transition Timings
| Token | Duration | Easing |
|-------|----------|--------|
| `--transition-fast` | 0.15s | cubic-bezier(0.4, 0, 0.2, 1) |
| `--transition-normal` | 0.25s | cubic-bezier(0.4, 0, 0.2, 1) |
| `--transition-slow` | 0.35s | cubic-bezier(0.4, 0, 0.2, 1) |
| `--transition-bounce` | 0.3s | cubic-bezier(0.34, 1.56, 0.64, 1) |
| `--transition-spring` | 0.5s | cubic-bezier(0.175, 0.885, 0.32, 1.275) |
| `--transition-smooth` | 0.4s | cubic-bezier(0.65, 0, 0.35, 1) |

### Keyframe Animations
| Name | Purpose |
|------|---------|
| `fadeIn` | Fade in elements |
| `spin` | Loading spinner |
| `shimmer` | Skeleton loading |
| `progressShimmer` | Animated progress bars |
| `scaleIn` | Scale + fade in |
| `slideUp` | Slide up + fade in |
| `pulse` | Pulsing opacity |
| `toast-slide-in` | Toast notification entry |
| `context-menu-in` | Context menu entry |
| `panel-slide-in` | Detail panel entry |
| `overlay-fade-in` | Modal overlay entry |
| `page-enter` | Reader page transition |
| `zoom-slide-in` | Zoom slider entry |

---

## Z-Index Scale

| Token | Value | Usage |
|-------|-------|-------|
| `--z-sidebar` | 100 | Sidebar |
| `--z-reader-controls` | 200 | Reader toolbar |
| `--z-overlay` | 300 | Overlay backgrounds |
| `--z-modal` | 500 | Modal containers |
| `--z-context-menu` | 600 | Context menus |
| `--z-dialog` | 700 | Dialogs |
| `--z-toast` | 900 | Toast notifications |
| `--z-tooltip` | 1000 | Tooltips |

---

## Layout

| Token | Value | Usage |
|-------|-------|-------|
| `--sidebar-width` | 240px | Expanded sidebar |
| `--sidebar-collapsed-width` | 64px | Collapsed sidebar |
| `--reader-topbar-height` | 48px | Reader top toolbar |
| `--reader-bottombar-height` | 48px | Reader bottom bar |
| `--statusbar-height` | 28px | Status bar |

---

## Component Styles

### Buttons (`.btn`)
| Variant | Background | Border | Text |
|---------|------------|--------|------|
| `btn-primary` | `--brand-primary` | None | White |
| `btn-secondary` | Transparent | `--border-color` | `--text-primary` |
| `btn-danger` | `--color-danger` | None | White |
| `btn-ghost` | Transparent | None | `--text-secondary` |

Sizes: `btn-sm`, `btn-lg`

### Cards (`.comic-card`, `.grid-card`)
- Background: `--bg-card`
- Border: 1px `--border-color`
- Radius: `--radius-lg`
- Hover: translateY(-6px), elevation-4, border-color brand

### Modals & Dialogs
- Overlay: `--bg-overlay` + backdrop-filter blur
- Container: `--bg-modal`, border, `--radius-xl`
- Animation: `modal-slide-in` with bounce easing

### Toasts
- Position: Fixed bottom center
- Animation: `toast-slide-in` with bounce
- Variants: success (green), error (red), info (blue)
- Backdrop: blur-lg

### Progress Bars
- Height: 4px (default), 6px (batch/import)
- Fill: gradient primary→accent
- Optional: `.active` modifier for shimmer animation

### Toggle/Switch
- Track: 36x20px pill
- Thumb: 14x14px circle
- Checked: brand primary background

### Skeleton Loading
- Base: `.skeleton` class
- Variants: `.skeleton-text`, `.skeleton-title`, `.skeleton-cover`
- Animation: shimmer (1.5s ease-in-out infinite)

---

## Accessibility

### Focus Indicators
- `:focus-visible` uses 2px solid `--brand-primary` outline with 2px offset
- All interactive elements (buttons, inputs, links) have visible focus states
- Custom focus rings on toggles, inputs, selects

### Keyboard Navigation
- All navigation items are `<button>` or `<a>` elements
- Context menu supports keyboard navigation
- Reader supports arrow keys for page navigation
- Ctrl+I opens About dialog

### Color Contrast
- Dark theme: text-primary (#F1F5F9) on bg-primary (#111827) = 15.5:1 ratio
- Meets WCAG AAA standards for all text sizes
- Brand colors maintain minimum 4.5:1 contrast on all backgrounds

---

## Usage Guidelines

### CSS Variable Usage
```css
/* ✅ Good: uses CSS variable */
.card { background: var(--bg-card); }

/* ❌ Bad: hardcoded color */
.card { background: #1E293B; }
```

### Adding New Tokens
1. Add to `src/styles/variables.css`
2. Include dark AND light theme values
3. Update this DESIGN_SYSTEM.md
4. Use throughout components

### Theming
- Dark theme is default (applied via `:root`)
- Light theme is applied via `[data-theme='light']`
- Both themes define ALL tokens for consistency
- Theme toggle is handled via `data-theme` attribute on `<html>`

---

*This design system is a living document. Last updated: July 2026.*
