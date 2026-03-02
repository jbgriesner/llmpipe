use std::pin::Pin;

use async_trait::async_trait;
use tokio_stream::Stream;

use crate::{chunk::Chunk, document::Document, embedding::Embedding, error::Result};

pub type DocumentStream = Pin<Box<dyn Stream<Item = Result<Document>> + Send + 'static>>;

#[async_trait]
pub trait Source: Send + Sync {
    async fn stream(&self) -> Result<DocumentStream>;
}

#[async_trait]
pub trait Transform: Send + Sync {
    fn name(&self) -> &str;
    async fn transform(&self, doc: Document) -> Result<Vec<Document>>;
}

#[async_trait]
pub trait Chunker: Send + Sync {
    async fn chunk(&self, doc: &Document) -> Result<Vec<Chunk>>;
}

#[async_trait]
pub trait Embedder: Send + Sync {
    async fn embed(&self, texts: &[String]) -> Result<Vec<Embedding>>;
    fn model_name(&self) -> &str;
    fn dimensions(&self) -> usize;
}

#[async_trait]
pub trait Sink: Send + Sync {
    async fn write(&self, chunks: &[Chunk]) -> Result<()>;

    async fn init(&self) -> Result<()> {
        Ok(())
    }

    async fn flush(&self) -> Result<()> {
        Ok(())
    }
}
