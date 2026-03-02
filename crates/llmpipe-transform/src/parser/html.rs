use llmpipe_core::{Document, PipelineError, Result};
use scraper::{Html, Selector};

pub struct HtmlParser;

impl HtmlParser {
    pub fn parse(mut doc: Document) -> Result<Document> {
        let html = Html::parse_document(&doc.content);

        // Remove script, style, noscript elements by selecting text from the rest
        let strip_sel = Selector::parse("script, style, noscript").unwrap();

        // Collect all text nodes, skipping stripped elements
        let mut text_parts: Vec<String> = Vec::new();

        for node in html.root_element().descendants() {
            // Skip text nodes inside script/style/noscript
            if let Some(text) = node.value().as_text() {
                // Check if any ancestor is in the stripped list
                let in_stripped = node.ancestors().any(|anc| {
                    anc.value()
                        .as_element()
                        .map(|el| {
                            matches!(el.name(), "script" | "style" | "noscript")
                        })
                        .unwrap_or(false)
                });

                if !in_stripped {
                    let t = text.trim();
                    if !t.is_empty() {
                        text_parts.push(t.to_string());
                    }
                }
            }
        }

        doc.content = text_parts.join(" ");
        doc.mime_type = "text/plain".to_string();
        Ok(doc)
    }
}
