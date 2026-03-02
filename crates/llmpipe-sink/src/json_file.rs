use std::path::{Path, PathBuf};

use async_trait::async_trait;
use tokio::fs::OpenOptions;
use tokio::io::AsyncWriteExt;
use tokio::sync::Mutex;
use tracing::debug;

use llmpipe_core::{Chunk, PipelineError, Result, Sink};

pub struct JsonFileSink {
    path: PathBuf,
    file: Mutex<Option<tokio::fs::File>>,
}

impl JsonFileSink {
    pub fn new(path: impl AsRef<Path>) -> Self {
        Self {
            path: path.as_ref().to_path_buf(),
            file: Mutex::new(None),
        }
    }
}

#[async_trait]
impl Sink for JsonFileSink {
    async fn init(&self) -> Result<()> {
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
            .await
            .map_err(|e| PipelineError::Sink(format!("failed to open {}: {}", self.path.display(), e)))?;

        *self.file.lock().await = Some(file);
        Ok(())
    }

    async fn write(&self, chunks: &[Chunk]) -> Result<()> {
        let mut guard = self.file.lock().await;
        let file = guard.as_mut().ok_or_else(|| {
            PipelineError::Sink("JsonFileSink not initialized — call init() first".to_string())
        })?;

        for chunk in chunks {
            let line = serde_json::to_string(chunk)
                .map_err(|e| PipelineError::Sink(format!("serialization error: {}", e)))?;
            debug!("writing chunk {} to {}", chunk.id, self.path.display());
            file.write_all(line.as_bytes()).await?;
            file.write_all(b"\n").await?;
        }
        Ok(())
    }

    async fn flush(&self) -> Result<()> {
        let mut guard = self.file.lock().await;
        if let Some(file) = guard.as_mut() {
            file.flush().await?;
        }
        Ok(())
    }
}
