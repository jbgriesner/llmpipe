use async_trait::async_trait;
use tracing::debug;

use llmpipe_core::{Document, PipelineError, Result, Transform};

use super::{html::HtmlParser, markdown::MarkdownParser, pdf::PdfParser, plaintext::PlaintextParser};

pub struct AutoParser {
    pub forced_format: Option<String>,
}

impl AutoParser {
    pub fn new(format: &str) -> Self {
        let forced = if format == "auto" {
            None
        } else {
            Some(format.to_string())
        };
        Self { forced_format: forced }
    }

    async fn dispatch(doc: Document, mime: &str) -> Result<Document> {
        debug!("parsing document {} as {}", doc.source_path, mime);
        match mime {
            m if m.contains("html") => HtmlParser::parse(doc),
            m if m.contains("markdown") || m.ends_with(".md") => MarkdownParser::parse(doc),
            m if m.contains("pdf") => PdfParser::parse(doc).await,
            _ => PlaintextParser::parse(doc),
        }
    }
}

#[async_trait]
impl Transform for AutoParser {
    fn name(&self) -> &str {
        "auto-parser"
    }

    async fn transform(&self, doc: Document) -> Result<Vec<Document>> {
        let mime = if let Some(ref fmt) = self.forced_format {
            fmt.clone()
        } else {
            doc.mime_type.clone()
        };

        let parsed = Self::dispatch(doc, &mime).await?;
        Ok(vec![parsed])
    }
}
