use async_trait::async_trait;

use llmpipe_core::{Chunk, Chunker, Document, Result};

pub struct CharChunker {
    pub max_chars: usize,
    pub overlap: usize,
}

impl CharChunker {
    pub fn new(max_chars: usize, overlap: usize) -> Self {
        Self { max_chars, overlap }
    }
}

#[async_trait]
impl Chunker for CharChunker {
    async fn chunk(&self, doc: &Document) -> Result<Vec<Chunk>> {
        if doc.content.is_empty() {
            return Ok(Vec::new());
        }

        let chars: Vec<char> = doc.content.chars().collect();
        let total = chars.len();

        if total <= self.max_chars {
            let chunk = Chunk::new(doc.id, 0, doc.content.clone(), total);
            return Ok(vec![chunk]);
        }

        let stride = if self.max_chars > self.overlap {
            self.max_chars - self.overlap
        } else {
            self.max_chars
        };

        let mut chunks = Vec::new();
        let mut start = 0;
        let mut chunk_index = 0;

        while start < total {
            let end = (start + self.max_chars).min(total);
            let text: String = chars[start..end].iter().collect();
            let len = text.len();
            chunks.push(Chunk::new(doc.id, chunk_index, text, len));
            chunk_index += 1;

            if end == total {
                break;
            }
            start += stride;
        }

        Ok(chunks)
    }
}
