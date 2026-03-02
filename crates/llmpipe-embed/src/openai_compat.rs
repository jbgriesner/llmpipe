use std::time::Duration;

use async_trait::async_trait;
use backoff::ExponentialBackoff;
use reqwest::{Client, StatusCode};
use serde::{Deserialize, Serialize};
use tracing::{debug, warn};

use llmpipe_core::{Embedding, Embedder, PipelineError, Result};

pub struct OpenAICompatibleEmbedder {
    client: Client,
    base_url: String,
    model: String,
    api_key: String,
    dimensions: usize,
}

impl OpenAICompatibleEmbedder {
    pub fn new(
        base_url: impl Into<String>,
        model: impl Into<String>,
        api_key: impl Into<String>,
        dimensions: usize,
    ) -> Result<Self> {
        let client = Client::builder()
            .timeout(Duration::from_secs(120))
            .build()
            .map_err(|e| PipelineError::Embed(format!("failed to build HTTP client: {}", e)))?;

        Ok(Self {
            client,
            base_url: base_url.into().trim_end_matches('/').to_string(),
            model: model.into(),
            api_key: api_key.into(),
            dimensions,
        })
    }
}

#[derive(Serialize)]
struct EmbedRequest<'a> {
    model: &'a str,
    input: &'a [String],
    encoding_format: &'static str,
}

#[derive(Deserialize)]
struct EmbedResponse {
    data: Vec<EmbedData>,
}

#[derive(Deserialize)]
struct EmbedData {
    index: usize,
    embedding: Vec<f32>,
}

#[async_trait]
impl Embedder for OpenAICompatibleEmbedder {
    async fn embed(&self, texts: &[String]) -> Result<Vec<Embedding>> {
        if texts.is_empty() {
            return Ok(Vec::new());
        }

        let url = format!("{}/embeddings", self.base_url);
        let model = self.model.clone();
        let api_key = self.api_key.clone();
        let client = self.client.clone();
        let texts_owned: Vec<String> = texts.to_vec();
        let dimensions = self.dimensions;

        let backoff = ExponentialBackoff {
            max_elapsed_time: Some(Duration::from_secs(60)),
            ..Default::default()
        };

        let response: EmbedResponse = backoff::future::retry(backoff, || {
            let url = url.clone();
            let model = model.clone();
            let api_key = api_key.clone();
            let client = client.clone();
            let texts_owned = texts_owned.clone();

            async move {
                debug!("sending embed request for {} texts to {}", texts_owned.len(), url);

                let req = EmbedRequest {
                    model: &model,
                    input: &texts_owned,
                    encoding_format: "float",
                };

                let resp = client
                    .post(&url)
                    .bearer_auth(&api_key)
                    .json(&req)
                    .send()
                    .await
                    .map_err(|e| {
                        backoff::Error::transient(PipelineError::Embed(format!(
                            "request failed: {}", e
                        )))
                    })?;

                let status = resp.status();
                match status {
                    StatusCode::TOO_MANY_REQUESTS | StatusCode::SERVICE_UNAVAILABLE => {
                        warn!("embed API returned {}, will retry", status);
                        Err(backoff::Error::transient(PipelineError::Embed(format!(
                            "HTTP {}", status
                        ))))
                    }
                    s if s.is_success() => {
                        let body: EmbedResponse = resp.json().await.map_err(|e| {
                            backoff::Error::permanent(PipelineError::Embed(format!(
                                "failed to deserialize response: {}", e
                            )))
                        })?;
                        Ok(body)
                    }
                    s => Err(backoff::Error::permanent(PipelineError::Embed(format!(
                        "HTTP error {}", s
                    )))),
                }
            }
        })
        .await?;

        // Sort by index to guarantee order
        let mut data = response.data;
        data.sort_by_key(|d| d.index);

        let embeddings = data
            .into_iter()
            .map(|d| Embedding::new(d.embedding, &model))
            .collect();

        Ok(embeddings)
    }

    fn model_name(&self) -> &str {
        &self.model
    }

    fn dimensions(&self) -> usize {
        self.dimensions
    }
}
