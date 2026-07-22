pub mod cache;
pub mod pipeline;
pub mod prompt;
/// AI Translation Engine
///
/// Modular translation system supporting multiple AI providers:
/// - OpenAI-compatible API (ChatGPT, etc.)
/// - MockProvider for development/testing
///
/// Pipeline:
/// ```text
/// OCR Text → Normalize → Merge blocks → Send to AI → Validate → Save to DB
/// ```
///
/// Architecture:
/// - provider: TranslationProvider trait + implementations
/// - pipeline: Text normalization, merging, validation
/// - prompt: AI prompt templates (separated from code)
/// - cache: Hash-based result caching
/// - queue: Job queue with pause/resume/cancel
pub mod provider;
pub mod queue;

pub use cache::*;
pub use pipeline::*;
pub use prompt::*;
pub use provider::*;
pub use queue::*;
