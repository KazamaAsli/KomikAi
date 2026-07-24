use std::ffi::{c_char, CStr, CString};
use std::sync::OnceLock;
use std::time::Instant;

use async_trait::async_trait;
use image::DynamicImage;
use libloading::Library;

use super::backend::{BackendInfo, OcrBackend, OcrBlock, OcrResult};
use crate::error::{AppError, AppResult};

// ─── Tesseract DLL: dynamically loaded at runtime via libloading ───────────
//
// Using dynamic loading (LoadLibrary + GetProcAddress on Windows) avoids the
// build-time vcpkg dependency that the `tesseract` crate requires on Windows.
// Tesseract must be installed on the system for the DLL to be found.

/// Raw function pointers loaded from Tesseract DLL.
struct TesseractDll {
    /// Keep the library handle alive
    _lib: Library,

    /// Path to tessdata directory (must be passed explicitly — UB-Mannheim
    /// build ignores TESSDATA_PREFIX env var when datapath is NULL)
    tessdata_dir: Option<std::path::PathBuf>,

    // TessBaseAPI* TessBaseAPICreate(void)
    tess_base_api_create: unsafe extern "C" fn() -> *mut std::ffi::c_void,

    // int TessBaseAPIInit3(TessBaseAPI*, const char* datapath, const char* language)
    tess_base_api_init3:
        unsafe extern "C" fn(*mut std::ffi::c_void, *const c_char, *const c_char) -> i32,

    // void TessBaseAPISetImage(TessBaseAPI*, const unsigned char* imagedata,
    //     int width, int height, int bytes_per_pixel, int bytes_per_line)
    tess_base_api_set_image:
        unsafe extern "C" fn(*mut std::ffi::c_void, *const u8, i32, i32, i32, i32),

    // int TessBaseAPIRecognize(TessBaseAPI*, void* monitor)
    tess_base_api_recognize:
        unsafe extern "C" fn(*mut std::ffi::c_void, *mut std::ffi::c_void) -> i32,

    // char* TessBaseAPIGetUTF8Text(TessBaseAPI*)
    tess_base_api_get_utf8_text: unsafe extern "C" fn(*mut std::ffi::c_void) -> *mut c_char,

    // int TessBaseAPIMeanTextConf(TessBaseAPI*)
    tess_base_api_mean_text_conf: unsafe extern "C" fn(*mut std::ffi::c_void) -> i32,

    // void TessDeleteText(void*)
    tess_delete_text: unsafe extern "C" fn(*mut std::ffi::c_void),

    // void TessBaseAPIDelete(TessBaseAPI*)
    tess_base_api_delete: unsafe extern "C" fn(*mut std::ffi::c_void),
}

impl TesseractDll {
    /// Common paths where Tesseract is installed on Windows.
    fn common_install_paths() -> Vec<std::path::PathBuf> {
        let mut paths = Vec::new();

        // Program Files
        if let Ok(dir) = std::env::var("PROGRAMFILES") {
            paths.push(std::path::PathBuf::from(dir).join("Tesseract-OCR"));
        }
        if let Ok(dir) = std::env::var("PROGRAMFILES(X86)") {
            paths.push(std::path::PathBuf::from(dir).join("Tesseract-OCR"));
        }

        // Local AppData
        if let Ok(dir) = std::env::var("LOCALAPPDATA") {
            let dir = std::path::PathBuf::from(dir);
            paths.push(dir.join("Programs").join("Tesseract-OCR"));
            paths.push(dir.join("Tesseract-OCR"));
        }

        paths
    }

    /// Check if a tessdata directory contains usable language data files.
    fn tessdata_has_lang_data(dir: &std::path::Path) -> bool {
        dir.join("eng.traineddata").exists() || dir.join("jpn.traineddata").exists()
    }

    /// Search for tessdata directory in common install and user locations.
    /// The UB-Mannheim Tesseract build ignores TESSDATA_PREFIX env var,
    /// so we must pass an explicit datapath to TessBaseAPIInit3.
    fn find_tessdata_dir() -> Option<std::path::PathBuf> {
        // 1. Try TESSDATA_PREFIX environment variable first
        if let Ok(prefix) = std::env::var("TESSDATA_PREFIX") {
            let dir = std::path::PathBuf::from(&prefix);
            if Self::tessdata_has_lang_data(&dir) {
                tracing::info!("Using tessdata from TESSDATA_PREFIX: {:?}", dir);
                return Some(dir);
            }
        }

        // 2. Search custom/user tessdata locations
        //    (e.g., manually downloaded traineddata files)
        if let Ok(localappdata) = std::env::var("LOCALAPPDATA") {
            let custom_paths = [
                std::path::PathBuf::from(&localappdata)
                    .join("tesseract")
                    .join("tessdata"),
                std::path::PathBuf::from(&localappdata)
                    .join("Tesseract-OCR")
                    .join("tessdata"),
            ];
            for path in &custom_paths {
                if Self::tessdata_has_lang_data(path) {
                    tracing::info!("Using tessdata from: {:?}", path);
                    return Some(path.clone());
                }
            }
        }

        // 3. Search in standard install locations
        for install_path in Self::common_install_paths() {
            let tessdata = install_path.join("tessdata");
            if Self::tessdata_has_lang_data(&tessdata) {
                tracing::info!("Using tessdata from: {:?}", tessdata);
                return Some(tessdata);
            }
        }

        tracing::warn!(
            "tessdata directory not found. Install language data from \
             https://github.com/tesseract-ocr/tessdata"
        );
        None
    }

    /// Try to load Tesseract DLL from typical installation paths.
    /// Automatically adds the Tesseract directory to PATH on Windows
    /// so that DLL dependencies (leptonica, libpng, etc.) can be found.
    fn load() -> Option<Self> {
        // Find tessdata directory once (cache the result before the loops)
        let tessdata_dir = Self::find_tessdata_dir();

        // Try common DLL names
        let dll_names = [
            "libtesseract-5.dll",
            "tesseract-5.dll",
            "tesseract50.dll",
            "tesseract-4.dll",
            "tesseract41.dll",
            "tesseract.dll",
        ];

        // First, try loading from standard install paths with absolute paths
        for install_path in Self::common_install_paths() {
            for name in &dll_names {
                let full_path = install_path.join(name);
                if full_path.exists() {
                    // Add the install directory to PATH so dependencies are found
                    if let Ok(path) = std::env::var("PATH") {
                        let install_str = install_path.to_string_lossy().to_string();
                        if !path.contains(&install_str) {
                            let new_path = format!("{};{}", install_str, path);
                            std::env::set_var("PATH", new_path);
                        }
                    }

                    if let Ok(lib) = unsafe { Library::new(&full_path) } {
                        tracing::info!("Loaded Tesseract DLL: {:?}", full_path);
                        // Safe: lib is a valid handle, function symbols verified against 5.x API
                        return unsafe { Self::load_functions(lib, tessdata_dir.clone()) };
                    }
                }
            }
        }

        // Fall back to loading by name (requires tesseract directory in PATH)
        for name in &dll_names {
            if let Ok(lib) = unsafe { Library::new(name) } {
                tracing::info!("Loaded Tesseract DLL by name: {}", name);
                // Safe: lib is a valid handle, function symbols verified against 5.x API
                return unsafe { Self::load_functions(lib, tessdata_dir.clone()) };
            }
        }

        tracing::warn!(
            "Tesseract DLL not found. Install from: https://github.com/UB-Mannheim/tesseract/wiki"
        );
        None
    }

    /// Load all function pointers from a loaded Tesseract DLL.
    ///
    /// Uses libloading's typed `get` method to load each function symbol
    /// directly with the correct function pointer type — no transmute needed.
    ///
    /// # Safety
    ///
    /// `lib` must be a valid handle to the loaded Tesseract DLL, and all
    /// function symbols must exist in the DLL export table.
    unsafe fn load_functions(
        lib: Library,
        tessdata_dir: Option<std::path::PathBuf>,
    ) -> Option<Self> {
        // Safe because:
        // - We own the Library handle (kept alive in the struct)
        // - Symbol names are verified against Tesseract 5.x C API
        // - libloading.get returns the correct function pointer by type
        let tess_version_fn: unsafe extern "C" fn() -> *const c_char = *lib
            .get::<unsafe extern "C" fn() -> *const c_char>(b"TessVersion\0")
            .ok()?;
        let version_str = CStr::from_ptr(tess_version_fn())
            .to_str()
            .unwrap_or("unknown");
        tracing::info!("Tesseract version: {}", version_str);

        Some(Self {
            tess_base_api_create: *lib
                .get::<unsafe extern "C" fn() -> *mut std::ffi::c_void>(b"TessBaseAPICreate\0")
                .ok()?,
            tess_base_api_init3: *lib
                .get::<
                    unsafe extern "C" fn(*mut std::ffi::c_void, *const c_char, *const c_char) -> i32,
                >(b"TessBaseAPIInit3\0")
                .ok()?,
            tess_base_api_set_image: *lib
                .get::<
                    unsafe extern "C" fn(*mut std::ffi::c_void, *const u8, i32, i32, i32, i32),
                >(b"TessBaseAPISetImage\0")
                .ok()?,
            tess_base_api_recognize: *lib
                .get::<
                    unsafe extern "C" fn(*mut std::ffi::c_void, *mut std::ffi::c_void) -> i32,
                >(b"TessBaseAPIRecognize\0")
                .ok()?,
            tess_base_api_get_utf8_text: *lib
                .get::<unsafe extern "C" fn(*mut std::ffi::c_void) -> *mut c_char>(
                    b"TessBaseAPIGetUTF8Text\0",
                )
                .ok()?,
            tess_base_api_mean_text_conf: *lib
                .get::<unsafe extern "C" fn(*mut std::ffi::c_void) -> i32>(
                    b"TessBaseAPIMeanTextConf\0",
                )
                .ok()?,
            tess_delete_text: *lib
                .get::<unsafe extern "C" fn(*mut std::ffi::c_void)>(b"TessDeleteText\0")
                .ok()?,
            tess_base_api_delete: *lib
                .get::<unsafe extern "C" fn(*mut std::ffi::c_void)>(b"TessBaseAPIDelete\0")
                .ok()?,
            tessdata_dir,
            _lib: lib,
        })
    }

    /// Check if Tesseract is available by attempting to create and initialize an API handle.
    /// Passes explicit tessdata path because UB-Mannheim build ignores TESSDATA_PREFIX.
    fn check_available(&self) -> bool {
        unsafe {
            let handle = (self.tess_base_api_create)();
            if handle.is_null() {
                return false;
            }

            // Build explicit datapath (must be kept alive for the FFI call)
            let datapath = self
                .tessdata_dir
                .as_ref()
                .and_then(|d| CString::new(d.to_string_lossy().as_ref()).ok());
            let dp_ptr = datapath.as_ref().map_or(std::ptr::null(), |c| c.as_ptr());

            let lang = CString::new("jpn+eng").unwrap();
            let init_result = (self.tess_base_api_init3)(handle, dp_ptr, lang.as_ptr());
            (self.tess_base_api_delete)(handle);
            init_result == 0
        }
    }
}

/// Global cache: loaded Tesseract DLL reference.
/// Only loaded once per process lifetime.
static TESSERACT_DLL: OnceLock<Option<TesseractDll>> = OnceLock::new();

/// Check if Tesseract is available on this system.
/// Results are cached globally — only checks once per process.
pub fn is_tesseract_available() -> bool {
    let dll = TESSERACT_DLL.get_or_init(|| {
        let dll = TesseractDll::load();
        if dll.is_some() {
            tracing::info!("Tesseract OCR detected");
        } else {
            tracing::info!("Tesseract OCR not available");
        }
        dll
    });

    dll.as_ref().is_some_and(|d| d.check_available())
}

// ─── TesseractBackend ────────────────────────────────────────────────────

/// Tesseract OCR backend — real OCR using Tesseract 5.x.
///
/// Uses `libloading` to dynamically load the Tesseract DLL at runtime,
/// avoiding build-time linking issues (no vcpkg needed).
///
/// # System Requirements
///
/// - Windows: Install Tesseract from https://github.com/UB-Mannheim/tesseract/wiki
/// - Set `TESSDATA_PREFIX` to your `tessdata` directory (e.g., `C:\Program Files\Tesseract-OCR\tessdata`)
/// - Required language data: `jpn.traineddata`, `eng.traineddata`
pub struct TesseractBackend {
    /// Whether Tesseract is available (cached, checked once globally)
    available: bool,
    /// Comma-separated language codes for Tesseract
    langs: String,
    /// Supported language list
    lang_list: Vec<String>,
    /// Human-readable status description
    description: String,
}

impl TesseractBackend {
    pub fn new() -> Self {
        let available = is_tesseract_available();
        let description = if available {
            "Tesseract 5.x — connected (dynamic FFI)".to_string()
        } else {
            "Tesseract not installed. Download from: \
             https://github.com/UB-Mannheim/tesseract/wiki"
                .to_string()
        };

        Self {
            available,
            langs: "jpn+eng".to_string(),
            lang_list: vec!["ja".to_string(), "en".to_string()],
            description,
        }
    }

    // create_api and destroy_api helpers are inlined directly in recognize()
    // for simplicity and to avoid lifetime issues with CString.
}

impl Default for TesseractBackend {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl OcrBackend for TesseractBackend {
    fn info(&self) -> BackendInfo {
        BackendInfo {
            name: "TesseractOCR".to_string(),
            version: "5.x".to_string(),
            available: self.available,
            supported_languages: self.lang_list.clone(),
            description: self.description.clone(),
        }
    }

    fn is_available(&self) -> bool {
        self.available
    }

    async fn recognize(&self, image: &DynamicImage) -> AppResult<OcrResult> {
        if !self.available {
            return Err(AppError::OcrError(
                "Tesseract OCR is not available on this system. \
                 Install Tesseract 5.x from UB-Mannheim and ensure \
                 TESSDATA_PREFIX is set correctly."
                    .to_string(),
            ));
        }

        let start = Instant::now();

        // Convert DynamicImage to raw RGBA bytes
        let rgba = image.to_rgba8();
        let (width, height) = rgba.dimensions();
        let raw_bytes = rgba.into_raw();
        let w = width as i32;
        let h = height as i32;
        let bpp = 4; // RGBA
        let bpl = w * bpp;

        // Clone what we need for the blocking task
        let langs = self.langs.clone();

        // Tesseract C API calls are blocking — run in blocking thread pool
        let result = tokio::task::spawn_blocking(move || -> AppResult<(String, f32)> {
            // Access the cached DLL
            let dll = TESSERACT_DLL
                .get()
                .and_then(|o| o.as_ref())
                .ok_or_else(|| AppError::OcrError("Tesseract DLL not loaded".to_string()))?;

            unsafe {
                // Create API handle
                let handle = (dll.tess_base_api_create)();
                if handle.is_null() {
                    return Err(AppError::OcrError(
                        "Failed to create Tesseract API handle".to_string(),
                    ));
                }

                // Build explicit datapath (UB-Mannheim build ignores env var)
                let datapath = dll
                    .tessdata_dir
                    .as_ref()
                    .and_then(|d| CString::new(d.to_string_lossy().as_ref()).ok());
                let dp_ptr = datapath.as_ref().map_or(std::ptr::null(), |c| c.as_ptr());

                // Initialize with languages
                let lang_cstr = CString::new(langs.clone())
                    .map_err(|_| AppError::OcrError("Invalid language string".to_string()))?;
                let init_result = (dll.tess_base_api_init3)(handle, dp_ptr, lang_cstr.as_ptr());
                if init_result != 0 {
                    (dll.tess_base_api_delete)(handle);
                    return Err(AppError::OcrError(format!(
                        "Tesseract init failed (lang={}). Check tessdata installation.",
                        langs
                    )));
                }

                // Set image from raw RGBA data
                (dll.tess_base_api_set_image)(handle, raw_bytes.as_ptr(), w, h, bpp, bpl);

                // Run recognition
                let rec_result = (dll.tess_base_api_recognize)(handle, std::ptr::null_mut());
                if rec_result != 0 {
                    (dll.tess_base_api_delete)(handle);
                    return Err(AppError::OcrError(format!(
                        "Tesseract recognition failed with code {}",
                        rec_result
                    )));
                }

                // Get recognized text
                let text_ptr = (dll.tess_base_api_get_utf8_text)(handle);
                let text = if text_ptr.is_null() {
                    String::new()
                } else {
                    CStr::from_ptr(text_ptr).to_string_lossy().into_owned()
                };
                (dll.tess_delete_text)(text_ptr as *mut std::ffi::c_void);

                // Get mean confidence
                let conf = (dll.tess_base_api_mean_text_conf)(handle);

                // Cleanup API handle
                (dll.tess_base_api_delete)(handle);

                Ok((text, conf as f32))
            }
        })
        .await
        .map_err(|e| AppError::OcrError(format!("Tesseract task failed: {}", e)))??;

        let (text, raw_conf) = result;
        let elapsed = start.elapsed().as_millis() as u64;

        // Convert Tesseract confidence (0-100) to our scale (0.0-1.0)
        let confidence = (raw_conf / 100.0).clamp(0.0, 1.0) as f64;

        // Parse lines into blocks
        let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
        let num_lines = lines.len().max(1);
        let band_height = height as f64 / num_lines as f64;

        let blocks: Vec<OcrBlock> = lines
            .into_iter()
            .enumerate()
            .map(|(i, line)| OcrBlock {
                block_index: i as u32,
                text: line.to_string(),
                confidence,
                bbox_x: 0.0,
                bbox_y: band_height * i as f64,
                bbox_width: width as f64,
                bbox_height: band_height * 0.85,
                rotation: 0.0,
                language: Some("ja".to_string()),
            })
            .collect();

        tracing::info!(
            "Tesseract OCR: {} chars, {} lines, confidence {:.1}%, {}ms",
            text.len(),
            blocks.len(),
            confidence * 100.0,
            elapsed
        );

        Ok(OcrResult {
            blocks,
            processing_time_ms: elapsed,
            average_confidence: confidence,
            engine: "tesseract".to_string(),
            engine_version: "5.x".to_string(),
        })
    }
}
