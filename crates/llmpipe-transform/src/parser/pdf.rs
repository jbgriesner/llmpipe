use llmpipe_core::{Document, PipelineError, Result};

pub struct PdfParser;

impl PdfParser {
    pub async fn parse(mut doc: Document) -> Result<Document> {
        if doc.raw_bytes.is_empty() {
            return Err(PipelineError::Parse {
                mime_type: "application/pdf".to_string(),
                message: "no raw bytes for PDF document".to_string(),
            });
        }

        let bytes = doc.raw_bytes.clone();
        let text = tokio::task::spawn_blocking(move || pdf_extract::extract_text_from_mem(&bytes))
            .await
            .map_err(|e| PipelineError::Parse {
                mime_type: "application/pdf".to_string(),
                message: format!("task panicked: {}", e),
            })?
            .map_err(|e| PipelineError::Parse {
                mime_type: "application/pdf".to_string(),
                message: e.to_string(),
            })?;

        doc.content = text;
        doc.raw_bytes = Vec::new(); // free memory
        doc.mime_type = "text/plain".to_string();
        Ok(doc)
    }
}
