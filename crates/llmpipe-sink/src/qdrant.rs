use async_trait::async_trait;
use qdrant_client::qdrant::{
    CreateCollectionBuilder, Distance, PointStruct, UpsertPointsBuilder, VectorParamsBuilder,
};
use qdrant_client::{Payload, Qdrant};
use serde_json::Value;
use tracing::{debug, info};

use llmpipe_core::{Chunk, PipelineError, Result, Sink};

pub struct QdrantSink {
    client: Qdrant,
    collection: String,
    dimensions: u64,
}

impl QdrantSink {
    pub fn new(url: &str, collection: impl Into<String>, dimensions: u64) -> Result<Self> {
        let client = Qdrant::from_url(url)
            .build()
            .map_err(|e| PipelineError::Sink(format!("failed to connect to Qdrant: {}", e)))?;

        Ok(Self {
            client,
            collection: collection.into(),
            dimensions,
        })
    }
}

#[async_trait]
impl Sink for QdrantSink {
    async fn init(&self) -> Result<()> {
        let exists = self
            .client
            .collection_exists(&self.collection)
            .await
            .map_err(|e| PipelineError::Sink(format!("Qdrant error: {}", e)))?;

        if !exists {
            info!(
                "creating Qdrant collection '{}' (dims={})",
                self.collection, self.dimensions
            );
            self.client
                .create_collection(
                    CreateCollectionBuilder::new(&self.collection)
                        .vectors_config(VectorParamsBuilder::new(self.dimensions, Distance::Cosine)),
                )
                .await
                .map_err(|e| PipelineError::Sink(format!("failed to create collection: {}", e)))?;
        } else {
            debug!("Qdrant collection '{}' already exists", self.collection);
        }

        Ok(())
    }

    async fn write(&self, chunks: &[Chunk]) -> Result<()> {
        let points: Vec<PointStruct> = chunks
            .iter()
            .filter_map(|chunk| {
                let embedding = chunk.embedding.as_ref()?;

                let mut map: std::collections::HashMap<String, Value> =
                    std::collections::HashMap::new();

                map.insert("content".to_string(), Value::String(chunk.content.clone()));
                map.insert(
                    "document_id".to_string(),
                    Value::String(chunk.document_id.to_string()),
                );
                map.insert(
                    "chunk_index".to_string(),
                    Value::Number(chunk.chunk_index.into()),
                );
                map.insert(
                    "token_count".to_string(),
                    Value::Number(chunk.token_count.into()),
                );

                for (k, v) in &chunk.metadata {
                    map.insert(k.clone(), v.clone());
                }

                let payload = Payload::from(map);

                Some(PointStruct::new(
                    chunk.id.to_string(),
                    embedding.vector.clone(),
                    payload,
                ))
            })
            .collect();

        if points.is_empty() {
            return Ok(());
        }

        debug!("upserting {} points into '{}'", points.len(), self.collection);
        self.client
            .upsert_points(UpsertPointsBuilder::new(&self.collection, points))
            .await
            .map_err(|e| PipelineError::Sink(format!("Qdrant upsert failed: {}", e)))?;

        Ok(())
    }
}

