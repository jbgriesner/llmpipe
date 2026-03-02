use async_trait::async_trait;

use llmpipe_core::{Chunk, Result, Sink};

pub struct ConsoleSink;

#[async_trait]
impl Sink for ConsoleSink {
    async fn write(&self, chunks: &[Chunk]) -> Result<()> {
        for chunk in chunks {
            println!(
                "[chunk {}/{} doc={}] ({} tokens) {}",
                chunk.chunk_index,
                chunk.id,
                chunk.document_id,
                chunk.token_count,
                &chunk.content[..chunk.content.len().min(120)],
            );
        }
        Ok(())
    }
}
