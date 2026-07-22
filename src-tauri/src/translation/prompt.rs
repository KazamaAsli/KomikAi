use serde::{Deserialize, Serialize};

/// Configuration for which prompt template to use
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromptConfig {
    /// Which prompt style to use
    pub style: PromptStyle,
    /// Custom template overrides (if empty, use built-in templates)
    pub custom_template: Option<String>,
    /// Source language
    pub source_lang: String,
    /// Target language
    pub target_lang: String,
    /// Whether to preserve character names
    pub preserve_names: bool,
    /// Terms to never translate
    pub preserve_terms: Vec<String>,
    /// Whether to preserve sound effects
    pub preserve_sfx: bool,
}

impl Default for PromptConfig {
    fn default() -> Self {
        Self {
            style: PromptStyle::Natural,
            custom_template: None,
            source_lang: "Japanese".to_string(),
            target_lang: "English".to_string(),
            preserve_names: true,
            preserve_terms: vec![],
            preserve_sfx: false,
        }
    }
}

/// Available translation styles
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum PromptStyle {
    /// Word-for-word literal translation
    Literal,
    /// Natural flowing translation
    Natural,
    /// Short/condensed translation
    Concise,
}

/// Prompt templates separated from code logic.
///
/// Each template can be overridden by providing a custom template string.
/// Templates use {source_lang}, {target_lang}, and other placeholders.
pub struct PromptTemplates;

impl PromptTemplates {
    /// Get the full system prompt for the given configuration.
    pub fn build(config: &PromptConfig) -> String {
        if let Some(custom) = &config.custom_template {
            return Self::substitute(custom, config);
        }

        match config.style {
            PromptStyle::Literal => Self::build_literal(config),
            PromptStyle::Natural => Self::build_natural(config),
            PromptStyle::Concise => Self::build_concise(config),
        }
    }

    /// Build a literal translation prompt.
    fn build_literal(config: &PromptConfig) -> String {
        let mut prompt = format!(
            r#"You are a professional manga translator. Your task is to translate text from {source} to {target}.

## Translation Style
- Translate word-for-word where possible
- Keep the original sentence structure
- Preserve all meaning without adding or removing content
- Maintain the original tone and register

## Rules
- Return ONLY the translated text, no explanations, no quotes
- Keep the same line breaks as the input
- Do not add any commentary or notes"#,
            source = config.source_lang,
            target = config.target_lang,
        );

        if config.preserve_names {
            prompt.push_str(
                "\n\n## Character Names\n- Do NOT translate character names or place names",
            );
        }

        if config.preserve_sfx {
            prompt.push_str("\n- Preserve sound effects (onomatopoeia) in their original form");
        }

        if !config.preserve_terms.is_empty() {
            prompt.push_str(&format!(
                "\n\n## Preserved Terms\nThe following terms must NOT be translated: {}",
                config.preserve_terms.join(", ")
            ));
        }

        prompt
    }

    /// Build a natural translation prompt.
    fn build_natural(config: &PromptConfig) -> String {
        let mut prompt = format!(
            r#"You are a professional manga translator. Your task is to translate text from {source} to {target}.

## Translation Style
- Create natural, flowing translations that sound like native {target}
- Adapt idioms and cultural references appropriately
- Maintain the character's voice and personality
- Use natural dialog patterns in {target}
- Keep the emotional tone intact

## Rules
- Return ONLY the translated text, no explanations
- Keep the same line breaks as the input
- Adapt the text to sound natural in {target}"#,
            source = config.source_lang,
            target = config.target_lang,
        );

        if config.preserve_names {
            prompt.push_str("\n\n## Character Names\n- Do NOT translate character names, place names, or trademarked terms");
        }

        if config.preserve_sfx {
            prompt.push_str("\n- Sound effects should be adapted to equivalent {target} sounds when possible, or kept in original form");
        }

        if !config.preserve_terms.is_empty() {
            prompt.push_str(&format!(
                "\n\n## Preserved Terms\nThe following terms must NOT be translated: {}",
                config.preserve_terms.join(", ")
            ));
        }

        prompt
    }

    /// Build a concise/short translation prompt.
    fn build_concise(config: &PromptConfig) -> String {
        let mut prompt = format!(
            r#"You are a professional manga translator. Translate from {source} to {target}.

Rules:
- Return ONLY the translated text
- Keep translations concise and within the same length as the original
- Preserve the core meaning
- Do not add explanations"#,
            source = config.source_lang,
            target = config.target_lang,
        );

        if config.preserve_names {
            prompt.push_str("\n- Never translate character names");
        }

        if !config.preserve_terms.is_empty() {
            prompt.push_str(&format!(
                "\n- Never translate these terms: {}",
                config.preserve_terms.join(", ")
            ));
        }

        prompt
    }

    /// Substitute placeholders in a custom template
    fn substitute(template: &str, config: &PromptConfig) -> String {
        template
            .replace("{source_lang}", &config.source_lang)
            .replace("{target_lang}", &config.target_lang)
            .replace("{source}", &config.source_lang)
            .replace("{target}", &config.target_lang)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_natural_prompt() {
        let config = PromptConfig {
            style: PromptStyle::Natural,
            source_lang: "Japanese".to_string(),
            target_lang: "English".to_string(),
            preserve_names: true,
            preserve_terms: vec!["ゴムゴムの実".to_string()],
            preserve_sfx: true,
            custom_template: None,
        };

        let prompt = PromptTemplates::build(&config);
        assert!(prompt.contains("Japanese"));
        assert!(prompt.contains("English"));
        assert!(prompt.contains("character names"));
        assert!(prompt.contains("ゴムゴムの実"));
        assert!(prompt.contains("sound effects"));
    }

    #[test]
    fn test_build_literal_prompt() {
        let config = PromptConfig {
            style: PromptStyle::Literal,
            ..Default::default()
        };

        let prompt = PromptTemplates::build(&config);
        assert!(prompt.contains("word-for-word"));
        assert!(prompt.contains("Character Names"));
    }

    #[test]
    fn test_custom_template_substitution() {
        let config = PromptConfig {
            custom_template: Some("Translate from {source_lang} to {target_lang}".to_string()),
            ..Default::default()
        };

        let prompt = PromptTemplates::build(&config);
        assert_eq!(prompt, "Translate from Japanese to English");
    }
}
