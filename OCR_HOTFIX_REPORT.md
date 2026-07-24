# OCR Hotfix Investigation Report

> **Date**: 2026-07-25  
> **Scope**: Full OCR pipeline audit — UI → React → Tauri → Rust → OCR Backend  
> **Status**: ⚠️ Investigation Complete — Production Backend Not Yet Implemented

---

## PHASE 1 — OCR Pipeline (UI → Backend)

### Full Data Flow

```
┌─────────────────────────────────────────────────────────────────────────┐
│ UI LAYER                                                                │
│                                                                         │
│  MockBackendIndicator.tsx           → Menampilkan "⚠️ MOCK" badge       │
│  TranslationOverlay.tsx             → Menampilkan hasil OCR             │
│  BatchManager.tsx                   → Memicu OCR melalui command        │
│  overlayStore.ts                    → State management hasil OCR         │
└───────────────────────┬─────────────────────────────────────────────────┘
                        │ invoke('run_ocr_on_page', ...)
                        ▼
┌─────────────────────────────────────────────────────────────────────────┐
│ TAURI COMMANDS (commands/ocr.rs)                                        │
│                                                                         │
│  run_ocr_on_page()    → OCR 1 halaman                                   │
│  run_ocr_on_comic()   → OCR seluruh komik                               │
│  get_ocr_results()    → Ambil hasil OCR dari DB                         │
│  get_ocr_backend_info() → Info backend (selalu "MockOCR")               │
│  cancel_ocr()         → Batalkan OCR                                    │
│  update_ocr_config()  → Update preprocessing config                     │
└───────────────────────┬─────────────────────────────────────────────────┘
                        │ state.ocr.run_ocr_on_page(...)
                        ▼
┌─────────────────────────────────────────────────────────────────────────┐
│ SERVICE LAYER (services/ocr_service.rs)                                 │
│                                                                         │
│  OcrServiceImpl                                                         │
│   ├── new()              → HARDCODE MockOcrBackend ← ❗ PENYEBAB UTAMA  │
│   ├── new_with_backend() → Method alternatif, TIDAK PERNAH DIPANGGIL    │
│   ├── backend_info()     → Return hardcoded {name: "MockOCR"}           │
│   ├── run_ocr_on_page()  → Lock engine, load image, call recognize      │
│   └── run_ocr_on_comic() → Iterate semua halaman                        │
└───────────────────────┬─────────────────────────────────────────────────┘
                        │ engine.recognize_page(...)
                        ▼
┌─────────────────────────────────────────────────────────────────────────┐
│ ENGINE LAYER (ocr/engine.rs)                                            │
│                                                                         │
│  OcrEngine (orchestrator)                                               │
│   ├── PreprocessPipeline (grayscale, contrast, noise, threshold)        │
│   ├── backend.recognize(&processed)      ← Panggil backend             │
│   ├── Cache check by page hash (blake3)                                 │
│   ├── Store results ke DB (ocr_pages + ocr_blocks tables)               │
│   └── Cancellation support (AtomicBool)                                 │
└───────────────────────┬─────────────────────────────────────────────────┘
                        │ backend.recognize(image)
                        ▼
┌─────────────────────────────────────────────────────────────────────────┐
│ BACKEND LAYER (ocr/backend.rs)                                          │
│                                                                         │
│  OcrBackend trait                                                       │
│   ├── info()         → BackendInfo                                      │
│   ├── recognize()    → DynamicImage → OcrResult                         │
│   └── is_available() → Apakah backend tersedia                          │
│                                                                         │
│  MockOcrBackend (SATU-SATUNYA implementasi)                             │
│   ├── name: "MockOCR"                                                   │
│   ├── recognize() → Simulasi 3 text block dengan confidence 0.75-0.91   │
│   └── is_available() → selalu true                                      │
└─────────────────────────────────────────────────────────────────────────┘
```

### Files in the Pipeline

| Layer | File | Peran |
|-------|------|-------|
| UI | `src/components/Reader/MockBackendIndicator.tsx` | Badge Mock |
| UI | `src/components/Reader/TranslationOverlay.tsx` | Render overlay OCR |
| UI | `src/components/Reader/ReaderView.tsx` | Reader utama |
| UI | `src/stores/overlayStore.ts` | State overlay & OCR |
| Tauri | `src-tauri/src/commands/ocr.rs` | Command handler OCR |
| Tauri | `src-tauri/src/lib.rs` (lines 96-104) | Registrasi command |
| Rust | `src-tauri/src/state.rs` (line 102) | Inisialisasi service |
| Rust | `src-tauri/src/services/ocr_service.rs` | Service layer |
| Rust | `src-tauri/src/ocr/engine.rs` | Engine orchestrator |
| Rust | `src-tauri/src/ocr/backend.rs` | Trait + MockBackend |
| Rust | `src-tauri/src/ocr/preprocess.rs` | Image preprocessing |

---

## PHASE 2 — Root Cause Analysis

### 🔴 Penyebab Utama #1: MockOcrBackend di-hardcode

**File**: `src-tauri/src/services/ocr_service.rs` — baris 74-75

```rust
pub fn new(db: SqlitePool, config: OcrEngineConfig) -> Self {
    let engine = OcrEngine::new(Box::new(MockOcrBackend::new()), config, db);
    //                                              ^^^^^^^^^^^^^^^^^^^^
    //              SELALU Mock — tidak ada seleksi backend!
```

### 🔴 Penyebab Utama #2: `state.rs` memanggil `new()` bukan `new_with_backend()`

**File**: `src-tauri/src/state.rs` — baris 102

```rust
let ocr = Arc::new(crate::services::OcrServiceImpl::new(
    db.clone(),
    Default::default(),
));
```

Meskipun `new_with_backend()` sudah tersedia di service, tidak pernah dipanggil.

### 🔴 Penyebab Utama #3: `backend_info()` di-hardcode

**File**: `src-tauri/src/services/ocr_service.rs` — baris 108-113

```rust
fn backend_info(&self) -> BackendInfo {
    BackendInfo {
        name: "MockOCR".to_string(),  // ← Hardcoded, tidak delegasi ke engine
        ...
    }
}
```

### 🔴 Penyebab Utama #4: Frontend hardcode `isOcrMock = true`

**File**: `src/components/Reader/MockBackendIndicator.tsx` — baris 21

```typescript
const isOcrMock = true; // MockOCR is always used (no real OCR backend)
```

Tidak ada query ke `get_ocr_backend_info` dari backend — status Mock ditentukan secara statis.

### 🔴 Penyebab Utama #5: `OcrEngineConfig::default()` menggunakan "mock"

**File**: `src-tauri/src/ocr/engine.rs` — baris 26-32

```rust
impl Default for OcrEngineConfig {
    fn default() -> Self {
        Self {
            backend_name: "mock".to_string(),
            ...
        }
    }
}
```

### 🔴 Penyebab Utama #6: Tidak ada real backend di Cargo.toml

**File**: `src-tauri/Cargo.toml`

Tidak ada dependency untuk:
- `tesseract` / `tesseract-rs` / `leptess`
- `windows` (untuk Windows OCR)
- Library OCR apapun

### 🔴 Penyebab Utama #7: TesseractBackend & WindowsOcrBackend hanya komentar

**File**: `src-tauri/src/ocr/mod.rs` — baris 5-6

```rust
/// - TesseractBackend: via tesseract-rs (requires Tesseract installed)
/// - WindowsOcrBackend: via windows crate (Windows only)
```

Kedua backend hanya disebut di dokumentasi — **tidak ada implementasi**.

Hanya 4 file yang ada di `src-tauri/src/ocr/`:
```
src-tauri/src/ocr/
├── backend.rs      → Trait + MockOcrBackend
├── engine.rs       → OcrEngine (orchestrator)
├── preprocess.rs   → PreprocessPipeline (grayscale, contrast, etc.)
└── mod.rs          → Module root + doc comments
```

### 🔴 Ringkasan 7 Akar Masalah

| # | Masalah | Severity | File |
|---|---------|----------|------|
| 1 | `MockOcrBackend` hardcode di `OcrServiceImpl::new()` | 🔴 Critical | `services/ocr_service.rs:75` |
| 2 | `state.rs` panggil `new()` bukan `new_with_backend()` | 🔴 Critical | `state.rs:102` |
| 3 | `backend_info()` hardcode "MockOCR" | 🟡 Medium | `services/ocr_service.rs:109` |
| 4 | Frontend `isOcrMock = true` hardcode | 🟡 Medium | `MockBackendIndicator.tsx:21` |
| 5 | `OcrEngineConfig` default "mock" | 🟢 Low | `ocr/engine.rs:28` |
| 6 | Tidak ada dependency Tesseract di Cargo.toml | 🔴 Critical | `Cargo.toml` |
| 7 | TesseractBackend & WindowsOcrBackend belum diimplementasi | 🔴 Critical | `ocr/mod.rs` |

---

## PHASE 3 — Production OCR Backend Status

### ❌ Belum Ada Backend Produksi

Backend OCR untuk produksi **belum dibuat**. Yang ada saat ini:

| Backend | Status | Keterangan |
|---------|--------|------------|
| `MockOcrBackend` | ✅ Selesai | Untuk development/testing — return teks simulasi |
| `TesseractBackend` | ❌ Belum ada | Hanya disebut di komentar `mod.rs` |
| `WindowsOcrBackend` | ❌ Belum ada | Hanya disebut di komentar `mod.rs` |

### Apa yang Diperlukan untuk Implementasi TesseractBackend

```
1. Cargo.toml
   └── Tambah: tesseract = "0.12"  (atau tesseract-rs)

2. src-tauri/src/ocr/tesseract.rs  (FILE BARU)
   ├── Struct TesseractBackend
   ├── impl OcrBackend for TesseractBackend
   │   ├── info() → BackendInfo
   │   ├── recognize(image) → OcrResult
   │   └── is_available() → cek Tesseract terinstal
   └── Load tessdata untuk bahasa Jepang & Inggris

3. src-tauri/src/ocr/mod.rs
   ├── pub mod tesseract;
   └── pub use tesseract::*;

4. src-tauri/src/services/ocr_service.rs
   ├── Deteksi otomatis: Tersedia → TesseractBackend, Tidak → MockBackend
   └── Atau: Backend bisa dipilih via konfigurasi

5. SISTEM
   └── Install Tesseract OCR:
       Windows: https://github.com/UB-Mannheim/tesseract/wiki
       └── Tambah tessdata untuk ja (Jepang) + eng (Inggris)
```

### Estimasi Kompleksitas

| Task | Effort | Risiko |
|------|--------|--------|
| Implementasi `TesseractBackend` | 1-2 hari | Rendah (trait sudah siap) |
| Wiring di service/state | 0.5 hari | Rendah |
| Testing dengan gambar nyata | 0.5 hari | Sedang |
| Bundle/install Tesseract | 0.5 hari | Sedang (dependensi sistem) |

### Arsitektur yang Sudah Siap

Aspek positif: arsitektur sudah dirancang dengan sangat baik untuk mendukung multiple backends:

```
OcrBackend trait ← trait-based, swappable
    ↑                    ↑
    │                    │
MockOcrBackend    TesseractBackend (akan dibuat)
    ↑                    ↑
    │                    │
new_with_backend()  auto-detect / config-based selection
```

Cukup buat `TesseractBackend` yang implement `OcrBackend`, dan rubah 1 baris di `state.rs` atau `ocr_service.rs`.

---

## PHASE 4 — Rencana Perbaikan

### Jika user menyetujui implementasi TesseractBackend:

1. **`src-tauri/Cargo.toml`** — Tambah dependency `tesseract`
2. **`src-tauri/src/ocr/tesseract.rs`** — File baru: TesseractBackend
3. **`src-tauri/src/ocr/mod.rs`** — Register module tesseract
4. **`src-tauri/src/services/ocr_service.rs`** — Auto-detect backend:
   - Jika Tesseract tersedia → gunakan TesseractBackend
   - Jika tidak → fallback ke MockOcrBackend
5. **`src-tauri/src/state.rs`** — Gunakan selection logic
6. **`src/components/Reader/MockBackendIndicator.tsx`** — Query real backend status via `get_ocr_backend_info`

### Quick Fix Tanpa Tesseract (jika hanya ingin Mock berfungsi lebih baik):

1. Perbaiki `backend_info()` di service agar delegasi ke engine
2. Frontend query `get_ocr_backend_info` alih-alih hardcode `true`
3. Hasil Mock tetap Mock, tapi status akurat sesuai backend aktual

---

## PHASE 5 — Build & Validation (Setelah Implementasi)

Setelah implementasi, jalankan:
```bash
cargo fmt
cargo clippy -- -D warnings
cargo check
npm run build
npm run tauri build
```

---

## Kesimpulan

| Item | Status |
|------|--------|
| Penyebab Utama | `OcrServiceImpl::new()` hardcode `MockOcrBackend` — tidak ada implementasi Tesseract |
| File yang Diubah | Belum ada — investigasi saja |
| Backend Produksi | ❌ **Belum ada** — TesseractBackend dan WindowsOcrBackend hanya dokumentasi |
| Mock Berfungsi? | ✅ Ya, MockOcrBackend return teks simulasi "berhasil" |
| OCR Real? | ❌ Tidak ada — semua return data palsu |
| Pipeline Engine | ✅ Siap — preprocessing, caching, DB storage semua berfungsi |
| Frontend Status | ⚠️ Hardcode `isOcrMock = true` — perlu diperbaiki jadi dynamic query |

### Rekomendasi

**Prioritas tertinggi**: Implementasi `TesseractBackend` dengan:
1. Integrasi library `tesseract-rs`
2. Buat struct + implement `OcrBackend`
3. Auto-detect ketersediaan Tesseract di sistem
4. Fallback ke Mock jika Tesseract tidak terinstal
5. Fix frontend agar query backend status secara real-time
