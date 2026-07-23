# 📦 Komik AI — Installation Guide

> **Version:** 1.0.0-rc1  
> **Platform:** Windows, macOS, Linux

---

## Table of Contents

1. [System Requirements](#system-requirements)
2. [Download](#download)
3. [Windows Installation](#windows-installation)
4. [macOS Installation](#macos-installation)
5. [Linux Installation](#linux-installation)
6. [Building from Source](#building-from-source)
7. [Post-Installation](#post-installation)
8. [Troubleshooting](#troubleshooting)

---

## System Requirements

| Component | Minimum | Recommended |
|-----------|---------|-------------|
| **CPU** | 2 cores, 2.0 GHz | 4+ cores, 2.5+ GHz |
| **RAM** | 4 GB | 8 GB |
| **Storage** | 500 MB free | 2 GB free (for comic library) |
| **Display** | 1280 × 800 | 1920 × 1080+ |
| **OS (Windows)** | Windows 10 64-bit | Windows 11 |
| **OS (macOS)** | macOS 11 (Big Sur) | macOS 14 (Sonoma)+ |
| **OS (Linux)** | Ubuntu 20.04+ / equivalent | Latest LTS |

---

## Download

Download the latest release from the [GitHub Releases](https://github.com/komik-ai/komik-ai/releases) page:

| Platform | File | Format |
|----------|------|--------|
| Windows | `Komik AI_{version}_x64.msi` | MSI Installer |
| Windows | `Komik AI_{version}_x64-setup.exe` | NSIS Installer |
| macOS | `Komik AI_{version}_x64.dmg` | Disk Image |
| Linux | `komik-ai_{version}_amd64.deb` | Debian Package |
| Linux | `Komik AI_{version}_x86_64.AppImage` | AppImage |

---

## Windows Installation

### Option 1: MSI Installer (Recommended)
1. Download the `.msi` file
2. Double-click the `.msi` file
3. Follow the Windows Installer wizard
4. Choose installation directory (default: `%ProgramFiles%\Komik AI`)
5. Click **Install**
6. Launch from **Start Menu → Komik AI** or desktop shortcut

### Option 2: NSIS Setup
1. Download the `-setup.exe` file
2. Double-click the `.exe` file
3. Follow the setup wizard
4. Choose components (optional: desktop shortcut, Start Menu folder)
5. Click **Install**
6. Launch from desktop shortcut

### Silent Installation (IT Administrators)
```powershell
# MSI silent install
msiexec /i "Komik AI_1.0.0_x64.msi" /quiet

# NSIS silent install
"Komik AI_1.0.0_x64-setup.exe" /S
```

### Uninstallation
- **Control Panel → Programs and Features → Komik AI → Uninstall**
- Or run `msiexec /x "Komik AI_1.0.0_x64.msi" /quiet`

---

## macOS Installation

1. Download the `.dmg` file
2. Double-click the `.dmg` file to mount it
3. Drag **Komik AI** to the **Applications** folder
4. Eject the disk image
5. Launch from **Applications → Komik AI**
6. _(First launch only)_ Go to **System Preferences → Security & Privacy → Open Anyway**

### Command Line Installation
```bash
# Mount and copy
hdiutil attach "Komik AI_1.0.0_x64.dmg"
cp -R "/Volumes/Komik AI/Komik AI.app" /Applications/
hdiutil detach "/Volumes/Komik AI"
```

---

## Linux Installation

### Debian / Ubuntu (.deb)
```bash
sudo dpkg -i komik-ai_1.0.0_amd64.deb
sudo apt-get install -f  # Install missing dependencies
```

### AppImage
```bash
chmod +x "Komik AI_1.0.0_x86_64.AppImage"
./"Komik AI_1.0.0_x86_64.AppImage"
```

### AppImage Desktop Integration (optional)
```bash
# Use AppImageLauncher for desktop integration
# Or create a .desktop file manually
```

---

## Building from Source

### Prerequisites
- [Node.js](https://nodejs.org/) v18+ (recommended: v22)
- [Rust](https://www.rust-lang.org/) (latest stable via rustup)
- [System dependencies for Tauri v2](https://v2.tauri.app/start/prerequisites/)

### Windows Build Prerequisites
- Microsoft Visual Studio Build Tools (C++ workload)
- WebView2 (included with Windows 10+)

### Linux Build Prerequisites
```bash
sudo apt install libwebkit2gtk-4.1-dev build-essential curl wget \
  file libxdo-dev libssl-dev libayatana-appindicator3-dev \
  librsvg2-dev
```

### Build Steps
```bash
# 1. Clone the repository
git clone https://github.com/komik-ai/komik-ai.git
cd komik-ai

# 2. Install frontend dependencies
npm install

# 3. Build in development mode
npm run tauri dev

# 4. Build for production
npm run tauri build
```

The final bundled application will be in:
- **Windows:** `src-tauri/target/release/bundle/msi/`
- **macOS:** `src-tauri/target/release/bundle/dmg/`
- **Linux:** `src-tauri/target/release/bundle/deb/`

---

## Post-Installation

### First Launch
1. Launch Komik AI
2. The splash screen will appear briefly
3. You'll see the **Welcome to Komik AI** onboarding screen
4. Click **Import Folder** or **Import CBZ** to add your first comic

### API Key Configuration
For translation features, configure your API key:
- **Via Settings UI:** Open Settings → Translation → API Key
- **Via Environment Variable:** Set `KOMIK_AI_API_KEY=your-key` before launch
- **Via Config File:** Edit the config file in the app data directory

### Data Directory
| Platform | Path |
|----------|------|
| Windows | `%APPDATA%/com.komik-ai/KomikAI/` |
| macOS | `~/Library/Application Support/com.komik-ai/KomikAI/` |
| Linux | `~/.local/share/com.komik-ai/KomikAI/` |

---

## Troubleshooting

### App won't launch
- Ensure your system meets the minimum requirements
- Check antivirus/firewall isn't blocking the application
- Run from terminal to see error output: `./Komik AI`

### Translation not working
- Verify `KOMIK_AI_API_KEY` environment variable is set
- Check API endpoint URL (default: `https://api.openai.com/v1`)
- Ensure your API key has sufficient credits

### Library import failing
- Check file permissions on the import directory
- Ensure CBZ files are valid ZIP archives
- Check the log file in the data directory

### Getting support
- Open an issue on [GitHub](https://github.com/komik-ai/komik-ai/issues)
- Check [KNOWN_ISSUES.md](./KNOWN_ISSUES.md) for known limitations
- Include log files when reporting issues

---

## License

MIT — © 2026 Komik AI. All rights reserved.
