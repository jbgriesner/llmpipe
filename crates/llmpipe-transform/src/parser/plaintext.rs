use llmpipe_core::{Document, Result};

pub struct PlaintextParser;

impl PlaintextParser {
    pub fn parse(doc: Document) -> Result<Document> {
        // Passthrough — content is already plain text
        Ok(doc)
    }
}
