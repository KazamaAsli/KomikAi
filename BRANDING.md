# 🎨 Komik AI — Brand Identity Guide

> **Version:** 1.0.0  
> **Last Updated:** July 2026  
> **Product:** Komik AI Desktop (Tauri + React + Rust)  
> **Slogan:** *Read Smarter with AI*

---

## Table of Contents

1. [Brand Story](#brand-story)
2. [Vision & Mission](#vision--mission)
3. [Core Values](#core-values)
4. [Logo & Usage](#logo--usage)
5. [Color Palette](#color-palette)
6. [Typography](#typography)
7. [Iconography](#iconography)
8. [Mascot](#mascot)
9. [Spacing & Layout](#spacing--layout)
10. [Tone of Voice](#tone-of-voice)
11. [Asset Structure](#asset-structure)
12. [Application Guidelines](#application-guidelines)

---

## Brand Story

Komik AI lahir dari visi untuk menjembatani kesenjangan bahasa dan budaya dalam dunia komik. Kami percaya bahwa setiap cerita bergambar layak dinikmati oleh siapa pun, di mana pun — tanpa hambatan bahasa.

Dengan kecerdasan buatan sebagai tulang punggung, Komik AI menghadirkan pengalaman membaca yang cerdas, cepat, dan menyenangkan. Bukan sekadar pembaca komik biasa, tetapi asisten AI yang memahami konteks, dialog, dan emosi dalam setiap panel.

Sejak awal, Komik AI dirancang untuk menjadi *platform reading companion* yang membantu pembaca menikmati ribuan komik dari berbagai bahasa, dengan sentuhan teknologi modern yang tetap mempertahankan esensi artistik dari setiap karya.

---

## Vision & Mission

### Vision

Menjadi *platform pembaca komit berbasis AI* yang paling dipercaya dan digunakan secara global — di mana setiap pembaca dapat menikmati komik dari seluruh dunia tanpa batasan bahasa.

### Mission

1. **Demokratisasi Akses Komik Global** — Menghilangkan hambatan bahasa dalam menikmati komik dari berbagai negara.
2. **Pengalaman Membaca Cerdas** — Menghadirkan teknologi AI yang intuitif tanpa mengganggu kenikmatan membaca.
3. **Kualitas Artistik Terjaga** — Memastikan setiap terjemahan dan overlay mempertahankan estetika asli komik.
4. **Performa & Keandalan** — Memberikan aplikasi desktop yang ringan, cepat, dan stabil.

### Core Values

| Value | Description |
|-------|-------------|
| **🎯 Precision** | Setiap deteksi gelembung, transkripsi OCR, dan terjemahan harus akurat |
| **🎨 Elegance** | Antarmuka minimalis, bersih, dan profesional |
| **⚡ Performance** | Cepat, efisien, dan responsif di semua hardware |
| **🌍 Accessibility** | Komik dari bahasa apa pun dapat dinikmati |
| **🔒 Privacy** | Data pengguna tidak pernah dikompromikan |
| **💡 Innovation** | Selalu menghadirkan yang terbaik dari teknologi AI |

---

## Logo & Usage

### Logo Master

File master logo adalah:
```
assets/branding/logo-master.svg
```

**⚠️ JANGAN PERNAH:**
- Mengubah proporsi, warna, atau bentuk logo
- Memutar, meregangkan, atau mendistorsi logo
- Menambahkan efek bayangan atau glow yang berlebihan
- Mengganti teks "AI" atau "Komik AI"
- Menggabungkan dengan elemen lain tanpa panduan resmi

### Logo Variants

| Variant | File | Use Case |
|---------|------|----------|
| **Master** | `logo-master.svg` | Default, app icon, branding |
| **Light** | `logo-light.svg` | Dark backgrounds, splash screen |
| **Dark** | `logo-dark.svg` | Light backgrounds, white themes |
| **Monochrome** | `logo-monochrome.svg` | Single-color prints, watermarks |
| **Horizontal** | `logo-horizontal.svg` | Wide layouts, website header |
| **Vertical** | `logo-vertical.svg` | Narrow spaces, mobile |

### Minimum Clear Space

```
┌─────────────────────────┐
│  [Clear space = 20% of  │
│   logo height on all    │
│   sides]                │
│                         │
│      [LOGO HERE]        │
│                         │
└─────────────────────────┘
```

### Minimum Size

| Medium | Minimum Width |
|--------|--------------|
| Desktop App | 32px |
| Web | 48px |
| Print | 1.5 cm |
| Favicon | 16px |

---

## Color Palette

### Brand Colors

| Name | Hex | Usage |
|------|-----|-------|
| **Brand Primary** | `#2563EB` | Primary actions, links, active states |
| **Brand Primary Dark** | `#1D4ED8` | Hover states, pressed states |
| **Brand Primary Light** | `#3B82F6` | Light backgrounds, badges |

### Accent Colors

| Name | Hex | Usage |
|------|-----|-------|
| **Accent** | `#06B6D4` | AI elements, highlights, glow effects |
| **Accent Dark** | `#0891B2` | Hover states for accent elements |
| **Accent Light** | `#22D3EE` | Light accent backgrounds |

### Semantic Colors

| Name | Hex | Usage |
|------|-----|-------|
| **Success** | `#22C55E` | Success states, completed items |
| **Warning** | `#F59E0B` | Warnings, in-progress items |
| **Danger** | `#EF4444` | Errors, destructive actions, delete |
| **Info** | `#3B82F6` | Informational elements |

### Dark Theme

| Name | Hex | Usage |
|------|-----|-------|
| **Background Primary** | `#111827` | Main app background |
| **Background Secondary** | `#1F2937` | Cards, panels, surfaces |
| **Background Tertiary** | `#374151` | Elevated surfaces, inputs |
| **Background Hover** | `#263548` | Hover state backgrounds |
| **Text Primary** | `#F1F5F9` | Main text content |
| **Text Secondary** | `#94A3B8` | Secondary text, metadata |
| **Text Muted** | `#64748B` | Placeholders, disabled text |
| **Border** | `#334155` | Borders, dividers, separators |
| **Border Focus** | `#2563EB` | Focus rings, active borders |

### Light Theme

| Name | Hex | Usage |
|------|-----|-------|
| **Background Primary** | `#F9FAFB` | Main app background |
| **Background Secondary** | `#FFFFFF` | Cards, panels, surfaces |
| **Background Hover** | `#F1F5F9` | Hover state backgrounds |
| **Text Primary** | `#1E293B` | Main text content |
| **Text Secondary** | `#64748B` | Secondary text, metadata |
| **Text Muted** | `#94A3B8` | Placeholders, disabled text |
| **Border** | `#E2E8F0` | Borders, dividers, separators |

---

## Typography

### Primary Font

**Inter** — A variable font designed for screens.

```
font-family: 'Inter', -apple-system, BlinkMacSystemFont, 'Segoe UI',
             Roboto, Oxygen, Ubuntu, Cantarell, sans-serif;
```

| Weight | Usage |
|--------|-------|
| 400 (Regular) | Body text, paragraphs |
| 500 (Medium) | Buttons, navigation items |
| 600 (SemiBold) | Section titles, emphasis |
| 700 (Bold) | Headings, brand name |
| 800 (ExtraBold) | Logo "AI" text, display |

### Monospace Font

For code, file paths, technical data:

```
font-family: 'JetBrains Mono', 'Fira Code', 'Cascadia Code', monospace;
```

### Type Scale

```
--text-xs:   11px  (labels, metadata)
--text-sm:   12px  (captions, timestamps)
--text-base: 13px  (body text)
--text-md:   14px  (UI text, buttons)
--text-lg:   16px  (section titles)
--text-xl:   18px  (dialog titles)
--text-2xl:  22px  (view headers)
--text-3xl:  28px  (splash title)
```

---

## Iconography

### Style
- **Weight:** Regular (outline-style, 1.5px stroke)
- **Size:** 16px, 18px, 20px, 24px (standard grid)
- **Rounding:** `stroke-linecap="round" stroke-linejoin="round"`
- **Color:** Current text color (inherit)

### Icon Sizes in UI

| Context | Size |
|---------|------|
| Navigation (sidebar) | 18px |
| Buttons | 16px |
| Status indicators | 12px |
| Empty states | 48px |
| Decorative | 24px |

### Emoji Usage
Emoji boleh digunakan sebagai ikon dekoratif non-kritis.  
Hindari emoji untuk:
- Actions penting (gunakan SVG icon)
- Navigation utama
- Status kritis

---

## Mascot

Komik AI memiliki maskot resmi berupa **robot kecil** yang terintegrasi dalam logo.

### Mascot Usage

| Context | Placement |
|---------|-----------|
| **Splash Screen** | Di logo utama (pojok kanan atas) |
| **Loading Screen** | Gunakan robot animasi |
| **Empty State** | Robot dengan buku kosong |
| **Welcome Screen** | Robot menyapa |
| **Tips & Hints** | Robot dengan buku petunjuk |

### Mascot Guidelines
- Jangan mengubah bentuk atau proporsi robot
- Warna: Gunakan gradient `#06B6D4 → #2563EB`
- Jangan membuat maskot baru
- Jangan menggunakan maskot di luar konteks aplikasi

---

## Spacing & Layout

### Spacing Scale

```
--space-2xs: 4px
--space-xs:  6px
--space-sm:  8px
--space-md:  12px
--space-lg:  16px
--space-xl:  20px
--space-2xl: 24px
--space-3xl: 32px
--space-4xl: 40px
```

### Border Radius

```
--radius-sm:   4px
--radius-md:   6px
--radius-lg:   8px
--radius-xl:   12px
--radius-2xl:  16px
--radius-full: 9999px
```

### Shadows

```
--shadow-sm:  0 1px 2px rgba(0,0,0,0.3)
--shadow-md:  0 4px 12px rgba(0,0,0,0.25)
--shadow-lg:  0 8px 24px rgba(0,0,0,0.3)
--shadow-glow: 0 0 12px rgba(37,99,235,0.3)
```

---

## Tone of Voice

### Brand Voice

| Attribute | Description |
|-----------|-------------|
| **Professional** | Tidak terlalu santai, tidak terlalu kaku |
| **Clear** | Instruksi dan feedback mudah dipahami |
| **Confident** | Menggunakan bahasa yang tegas dan pasti |
| **Helpful** | Berorientasi membantu pengguna |
| **Modern** | Menggunakan istilah teknologi terkini |

### Writing Guidelines

- Gunakan **bahasa Indonesia** untuk UI utama (target pasar utama)
- Simpan istilah teknis dalam **Bahasa Inggris** (OCR, AI, Batch)
- Hindari jargon yang tidak perlu
- Gunakan active voice
- Button labels: verbs (`Import`, `Translate`, `Delete`)
- Error messages: jelas + solusi (`File not found. Check the path and try again.`)

### Examples

| ✅ Do | ❌ Don't |
|-------|----------|
| "Start reading" | "Click here to commence the reading operation" |
| "3 files imported" | "The import process has successfully completed for 3 files" |
| "Translation failed" | "An error occurred during the translation phase" |

---

## Asset Structure

```
assets/
├── branding/                    # Brand Kit utama
│   ├── logo-master.svg          # Master logo (sumber utama)
│   ├── logo-light.svg           # Varian untuk background gelap
│   ├── logo-dark.svg            # Varian untuk background terang
│   ├── logo-monochrome.svg      # Varian monokrom
│   ├── logo-horizontal.svg      # Layout horizontal
│   ├── logo-vertical.svg        # Layout vertikal
│   ├── favicon.svg              # Favicon SVG
│   ├── icon.ico                 # Windows icon (multi-size)
│   ├── android/
│   │   ├── foreground.svg       # Android adaptive icon foreground
│   │   └── background.svg       # Android adaptive icon background
│   ├── windows/                 # Windows icons (generated by tauri icon)
│   ├── github/
│   │   ├── banner.svg           # GitHub profile banner
│   │   └── social-preview.svg   # Social share preview
│   └── splash/                  # Splash screen assets
├── mascot/                      # Mascot assets
├── icons/                       # UI icons
└── logo/                        # Legacy (deprecated)
```

---

## Application Guidelines

### Window
- **Title:** "Komik AI"
- **App Name:** "Komik AI"
- **Product Name:** "Komik AI"
- **Version:** `1.0.0`
- **Copyright:** `© 2026 Komik AI`

### Status Bar
- Format: `Komik AI v{version}`
- Contoh: `Komik AI v1.0.0`

### Splash Screen
- Durasi: ~1.8 detik
- Animasi: Loading bar gradient
- Transisi: Fade out (400ms)
- Tagline: "Read Smarter with AI"

### About Dialog
- Tampilkan: Logo, Nama, Tagline, Version, Build, Engine, License
- Akses: `Ctrl+I` atau klik version di StatusBar

---

*This brand guide is a living document. Last updated: July 2026.*
