pub mod analyzer;
pub mod cache;
pub mod debug;
/// Bubble Detection Engine
///
/// Detects speech bubbles, thought bubbles, caption boxes, and narration boxes
/// from comic/manga page images. Matches detected bubbles with OCR text blocks.
///
/// Architecture:
/// ```text
/// BubbleEngine (orchestrator)
///   ├── Detector    — Image processing to find bubble candidates
///   ├── Analyzer    — Classify bubbles by type
///   ├── Matcher     — Link bubbles to OCR blocks
///   ├── Cache       — Hash-based result caching
///   └── Debug       — Visualization helpers
/// ```
pub mod detector;
pub mod matcher;

pub use analyzer::*;
pub use cache::*;
pub use debug::*;
pub use detector::*;
pub use matcher::*;
