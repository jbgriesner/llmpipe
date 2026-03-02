use async_trait::async_trait;
use tiktoken_rs::CoreBPE;
use tracing::debug;

use llmpipe_core::{Chunk, Chunker, Document, PipelineError, Result};

pub struct TokenAwareChunker {
    pub max_tokens: usize,
    pub overlap: usize,
    pub encoding_name: String,
}

impl TokenAwareChunker {
    pub fn new(max_tokens: usize, overlap: usize, encoding_name: &str) -> Result<Self> {
        // Validate by trying to load the encoding
        let _bpe = load_bpe(encoding_name)?;
        Ok(Self {
            max_tokens,
            overlap,
            encoding_name: encoding_name.to_string(),
        })
    }
}

fn load_bpe(encoding_name: &str) -> Result<CoreBPE> {
    match encoding_name {
        "cl100k_base" => tiktoken_rs::cl100k_base().map_err(|e| PipelineError::Chunk(e.to_string())),
        "o200k_base" => tiktoken_rs::o200k_base().map_err(|e| PipelineError::Chunk(e.to_string())),
        "p50k_base" => tiktoken_rs::p50k_base().map_err(|e| PipelineError::Chunk(e.to_string())),
        other => Err(PipelineError::Chunk(format!(
            "unsupported encoding: '{}'. Supported: cl100k_base, o200k_base, p50k_base",
            other
        ))),
    }
}

#[async_trait]
impl Chunker for TokenAwareChunker {
    async fn chunk(&self, doc: &Document) -> Result<Vec<Chunk>> {
        if doc.content.is_empty() {
            return Ok(Vec::new());
        }

        let content = doc.content.clone();
        let max_tokens = self.max_tokens;
        let overlap = self.overlap;
        let encoding_name = self.encoding_name.clone();
        let doc_id = doc.id;
        let source_path = doc.source_path.clone();

        let chunks = tokio::task::spawn_blocking(move || -> Result<Vec<Chunk>> {
            let bpe = load_bpe(&encoding_name)?;
            let tokens = bpe.encode_with_special_tokens(&content);

            if tokens.is_empty() {
                return Ok(Vec::new());
            }

            let stride = if max_tokens > overlap {
                max_tokens - overlap
            } else {
                max_tokens
            };

            let mut chunks = Vec::new();
            let mut chunk_index = 0;
            let mut start = 0;

            while start < tokens.len() {
                let end = (start + max_tokens).min(tokens.len());
                let window = &tokens[start..end];

                let text = bpe
                    .decode(window.to_vec())
                    .map_err(|e| PipelineError::Chunk(e.to_string()))?;

                let token_count = window.len();

                debug!(
                    "chunk {}: tokens {}..{} ({} tokens) from {}",
                    chunk_index, start, end, token_count, source_path
                );

                let chunk = Chunk::new(doc_id, chunk_index, text, token_count);
                chunks.push(chunk);

                chunk_index += 1;

                if end == tokens.len() {
                    break;
                }
                start += stride;
            }

            Ok(chunks)
        })
        .await
        .map_err(|e| PipelineError::Chunk(format!("task panicked: {}", e)))??;

        Ok(chunks)
    }
}
