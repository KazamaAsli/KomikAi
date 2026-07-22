/// OCR Engine Module
///
/// Modular OCR system supporting multiple backends:
/// - MockBackend: for development/testing
/// - TesseractBackend: via tesseract-rs (requires Tesseract installed)
/// - WindowsOcrBackend: via windows crate (Windows only)
///
/// Architecture:
/// ```text
/// OcrEngine (orchestrator)
///   ├── OcrBackend trait (abstract OCR)
///   ├── PreprocessPipeline (image preprocessing)
///   ├── OcrCache (hash-based result caching)
///   └── Database (store results)
/// ```
pub mod backend;
pub mod engine;
pub mod preprocess;

pub use backend::*;
pub use engine::*;
pub use preprocess::*;
