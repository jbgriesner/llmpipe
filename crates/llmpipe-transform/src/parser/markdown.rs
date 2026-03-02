use llmpipe_core::{Document, Result};
use pulldown_cmark::{Event, Parser, Tag, TagEnd};

pub struct MarkdownParser;

impl MarkdownParser {
    pub fn parse(mut doc: Document) -> Result<Document> {
        let parser = Parser::new(&doc.content);
        let mut text_parts: Vec<String> = Vec::new();
        let mut in_code_block = false;

        for event in parser {
            match event {
                Event::Text(text) => {
                    text_parts.push(text.to_string());
                }
                Event::Code(code) => {
                    text_parts.push(code.to_string());
                }
                Event::Start(Tag::CodeBlock(_)) => {
                    in_code_block = true;
                }
                Event::End(TagEnd::CodeBlock) => {
                    in_code_block = false;
                }
                Event::SoftBreak | Event::HardBreak => {
                    text_parts.push(" ".to_string());
                }
                _ => {}
            }
        }

        doc.content = text_parts.join("");
        doc.mime_type = "text/plain".to_string();
        Ok(doc)
    }
}
