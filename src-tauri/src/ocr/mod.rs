/// OCR Engine Module
///
/// Modular OCR system supporting multiple backends:
/// - MockBackend: for development/testing
/// - TesseractBackend: production OCR via Tesseract 5.x (auto-detected)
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
pub mod tesseract;

pub use backend::*;
pub use engine::*;
pub use preprocess::*;
pub use tesseract::*;
