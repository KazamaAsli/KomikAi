use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use crate::error::{AppError, AppResult};

/// A single translation result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslationResponse {
    pub translated_text: String,
    pub provider: String,
    pub model: String,
    pub confidence: Option<f64>,
    pub usage: Option<UsageInfo>,
}

/// Token usage information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageInfo {
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub total_tokens: u32,
}

/// A block of text to translate
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslateRequest {
    pub text: String,
    pub source_lang: String,
    pub target_lang: String,
    pub context: Option<String>,
    pub preserve_names: bool,
    pub preserve_terms: Vec<String>,
}

/// Provider metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderInfo {
    pub name: String,
    pub model: String,
    pub available: bool,
    pub max_context_length: u32,
    pub supports_streaming: bool,
}

/// AI Translation Provider trait
#[async_trait]
pub trait TranslationProvider: Send + Sync {
    /// Get provider metadata
    fn info(&self) -> ProviderInfo;

    /// Translate a single text block
    async fn translate(
        &self,
        request: &TranslateRequest,
        prompt_template: &str,
    ) -> AppResult<TranslationResponse>;

    /// Check if the provider is available
    fn is_available(&self) -> bool {
        true
    }
}

// ─── OpenAI-Compatible Provider ───────────────────────────────────────────

/// Configuration for OpenAI-compatible API
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAiConfig {
    pub api_url: String,
    pub api_key: String,
    pub model: String,
    pub max_tokens: u32,
    pub temperature: f64,
    pub timeout_secs: u64,
}

impl Default for OpenAiConfig {
    fn default() -> Self {
        Self {
            api_url: "https://api.openai.com/v1/chat/completions".to_string(),
            api_key: String::new(),
            model: "gpt-4o-mini".to_string(),
            max_tokens: 1024,
            temperature: 0.3,
            timeout_secs: 30,
        }
    }
}

/// OpenAI-compatible provider (works with OpenAI, Groq, DeepSeek, Ollama, etc.)
pub struct OpenAiProvider {
    config: OpenAiConfig,
    client: reqwest::Client,
}

impl OpenAiProvider {
    pub fn new(config: OpenAiConfig) -> Self {
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(config.timeout_secs))
            .build()
            .unwrap_or_default();
        Self { config, client }
    }

    /// Format messages for the chat completion API
    fn build_messages(
        &self,
        request: &TranslateRequest,
        prompt_template: &str,
    ) -> Vec<serde_json::Value> {
        let system_prompt = if !prompt_template.is_empty() {
            prompt_template.to_string()
        } else {
            format!(
                "You are a professional manga/comic translator. Translate the following text from {} to {}.\n\
                 Rules:\n\
                 - Keep character names unchanged\n\
                 - Preserve sound effects if possible\n\
                 - Maintain the original meaning and tone\n\
                 - Return ONLY the translated text, no explanations",
                request.source_lang, request.target_lang
            )
        };

        let mut messages = vec![serde_json::json!({"role": "system", "content": system_prompt})];

        // Add context if available
        if let Some(ctx) = &request.context {
            messages.push(
                serde_json::json!({"role": "system", "content": format!("Context: {}", ctx)}),
            );
        }

        // Add preserved terms
        if !request.preserve_terms.is_empty() {
            let terms = request.preserve_terms.join(", ");
            messages.push(serde_json::json!({
                "role": "system",
                "content": format!("The following terms must NOT be translated: {}", terms)
            }));
        }

        // Add the text to translate
        messages.push(serde_json::json!({"role": "user", "content": request.text}));

        messages
    }
}

#[async_trait]
impl TranslationProvider for OpenAiProvider {
    fn info(&self) -> ProviderInfo {
        ProviderInfo {
            name: "openai-compatible".to_string(),
            model: self.config.model.clone(),
            available: !self.config.api_key.is_empty(),
            max_context_length: 128000,
            supports_streaming: false,
        }
    }

    async fn translate(
        &self,
        request: &TranslateRequest,
        prompt_template: &str,
    ) -> AppResult<TranslationResponse> {
        if self.config.api_key.is_empty() {
            return Err(AppError::TranslationError(
                "API key not configured. Set the API key in settings.".to_string(),
            ));
        }

        let messages = self.build_messages(request, prompt_template);

        let body = serde_json::json!({
            "model": self.config.model,
            "messages": messages,
            "max_tokens": self.config.max_tokens,
            "temperature": self.config.temperature,
        });

        let response = self
            .client
            .post(&self.config.api_url)
            .header("Authorization", format!("Bearer {}", self.config.api_key))
            .header("Content-Type", "application/json")
            .json(&body)
            .send()
            .await
            .map_err(|e| {
                if e.is_timeout() {
                    AppError::TranslationError("Request timed out".to_string())
                } else if e.is_connect() {
                    AppError::TranslationError(format!("Connection failed: {}", e))
                } else {
                    AppError::TranslationError(format!("API request failed: {}", e))
                }
            })?;

        if !response.status().is_success() {
            let status = response.status();
            let body_text = response.text().await.unwrap_or_default();
            return if status.as_u16() == 429 {
                Err(AppError::TranslationError(
                    "Rate limited by API provider".to_string(),
                ))
            } else if status.is_server_error() {
                Err(AppError::TranslationError(format!(
                    "Provider server error: {}",
                    body_text
                )))
            } else {
                Err(AppError::TranslationError(format!(
                    "API error ({}): {}",
                    status, body_text
                )))
            };
        }

        let result: serde_json::Value = response
            .json()
            .await
            .map_err(|e| AppError::TranslationError(format!("Invalid API response: {}", e)))?;

        let translated_text = result["choices"][0]["message"]["content"]
            .as_str()
            .ok_or_else(|| AppError::TranslationError("Empty response from provider".to_string()))?
            .trim()
            .to_string();

        let usage = result["usage"].as_object().map(|u| UsageInfo {
            prompt_tokens: u.get("prompt_tokens").and_then(|v| v.as_u64()).unwrap_or(0) as u32,
            completion_tokens: u
                .get("completion_tokens")
                .and_then(|v| v.as_u64())
                .unwrap_or(0) as u32,
            total_tokens: u.get("total_tokens").and_then(|v| v.as_u64()).unwrap_or(0) as u32,
        });

        Ok(TranslationResponse {
            translated_text,
            provider: "openai-compatible".to_string(),
            model: self.config.model.clone(),
            confidence: Some(0.9), // OpenAI doesn't provide confidence per-translation
            usage,
        })
    }
}

// ─── Mock Provider ────────────────────────────────────────────────────────

/// Mock translation provider for development and testing.
/// Returns simulated translations without calling any external API.
pub struct MockTranslationProvider {
    simulate_delay_ms: u64,
}

impl MockTranslationProvider {
    pub fn new() -> Self {
        Self {
            simulate_delay_ms: 30,
        }
    }

    pub fn with_delay(delay_ms: u64) -> Self {
        Self {
            simulate_delay_ms: delay_ms,
        }
    }
}

impl Default for MockTranslationProvider {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl TranslationProvider for MockTranslationProvider {
    fn info(&self) -> ProviderInfo {
        ProviderInfo {
            name: "mock".to_string(),
            model: "mock-translator-v1".to_string(),
            available: true,
            max_context_length: 4096,
            supports_streaming: false,
        }
    }

    async fn translate(
        &self,
        request: &TranslateRequest,
        _prompt_template: &str,
    ) -> AppResult<TranslationResponse> {
        // Simulate processing delay
        if self.simulate_delay_ms > 0 {
            tokio::time::sleep(std::time::Duration::from_millis(self.simulate_delay_ms)).await;
        }

        // Mock translation: prefix text with [TRANS] and add target language marker
        let translated_text = format!(
            "[{}→{}] {}",
            request.source_lang.to_uppercase(),
            request.target_lang.to_uppercase(),
            request.text
        );

        Ok(TranslationResponse {
            translated_text,
            provider: "mock".to_string(),
            model: "mock-translator-v1".to_string(),
            confidence: Some(0.85),
            usage: Some(UsageInfo {
                prompt_tokens: 0,
                completion_tokens: 0,
                total_tokens: 0,
            }),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_mock_provider() {
        let provider = MockTranslationProvider::new();
        let request = TranslateRequest {
            text: "こんにちは".to_string(),
            source_lang: "ja".to_string(),
            target_lang: "en".to_string(),
            context: None,
            preserve_names: true,
            preserve_terms: vec![],
        };

        let result = provider.translate(&request, "").await.unwrap();
        assert!(result.translated_text.contains("こんにちは"));
        assert!(result.translated_text.contains("JA→EN"));
        assert_eq!(result.provider, "mock");
    }

    #[tokio::test]
    async fn test_mock_provider_with_names() {
        let provider = MockTranslationProvider::new();
        let request = TranslateRequest {
            text: "モンキー・D・ルフィ says こんにちは".to_string(),
            source_lang: "ja".to_string(),
            target_lang: "en".to_string(),
            context: Some("One Piece manga chapter 1".to_string()),
            preserve_names: true,
            preserve_terms: vec!["ゴムゴムの実".to_string()],
        };

        let result = provider.translate(&request, "").await.unwrap();
        assert!(result.translated_text.contains("JA→EN"));
        assert_eq!(result.provider, "mock");
    }

    #[tokio::test]
    async fn test_openai_provider_no_key() {
        let config = OpenAiConfig {
            api_key: String::new(),
            ..Default::default()
        };
        let provider = OpenAiProvider::new(config);
        let request = TranslateRequest {
            text: "test".to_string(),
            source_lang: "ja".to_string(),
            target_lang: "en".to_string(),
            context: None,
            preserve_names: true,
            preserve_terms: vec![],
        };

        let result = provider.translate(&request, "").await;
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("API key not configured"));
    }
}
