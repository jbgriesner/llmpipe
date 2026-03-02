use async_trait::async_trait;
use unicode_normalization::UnicodeNormalization;

use llmpipe_core::{Document, Result, Transform};

pub struct TextNormalizer {
    pub collapse_whitespace: bool,
    pub unicode_nfc: bool,
    pub strip_control_chars: bool,
}

impl Default for TextNormalizer {
    fn default() -> Self {
        Self {
            collapse_whitespace: true,
            unicode_nfc: true,
            strip_control_chars: true,
        }
    }
}

impl TextNormalizer {
    pub fn normalize(&self, text: &str) -> String {
        let mut s = text.to_string();

        if self.unicode_nfc {
            s = s.nfc().collect::<String>();
        }

        if self.strip_control_chars {
            s = s
                .chars()
                .filter(|c| !c.is_control() || *c == '\n' || *c == '\r' || *c == '\t')
                .collect();
        }

        if self.collapse_whitespace {
            // Collapse runs of horizontal whitespace (spaces/tabs) but preserve newlines
            let mut result = String::with_capacity(s.len());
            let mut prev_was_space = false;
            for c in s.chars() {
                if c == ' ' || c == '\t' {
                    if !prev_was_space {
                        result.push(' ');
                    }
                    prev_was_space = true;
                } else {
                    prev_was_space = false;
                    result.push(c);
                }
            }
            s = result;
        }

        s.trim().to_string()
    }
}

#[async_trait]
impl Transform for TextNormalizer {
    fn name(&self) -> &str {
        "text-normalizer"
    }

    async fn transform(&self, mut doc: Document) -> Result<Vec<Document>> {
        doc.content = self.normalize(&doc.content);
        Ok(vec![doc])
    }
}
