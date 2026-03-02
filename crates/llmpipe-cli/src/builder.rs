use anyhow::{anyhow, Result};

use llmpipe_chunk::{CharChunker, TokenAwareChunker};
use llmpipe_config::{
    ChunkerStrategy, PipelineConfig, SinkBackend, SinkStepConfig, StepConfig,
};
use llmpipe_core::{Chunker, Embedder, Sink, Source, Transform};
use llmpipe_embed::OpenAICompatibleEmbedder;
use llmpipe_ingest::FilesystemSource;
use llmpipe_sink::{ConsoleSink, JsonFileSink, QdrantSink};
use llmpipe_transform::{AutoParser, TextNormalizer};

pub struct BuiltPipeline {
    pub source: Box<dyn Source>,
    pub transforms: Vec<Box<dyn Transform>>,
    pub chunker: Box<dyn Chunker>,
    pub embedder: Option<Box<dyn Embedder>>,
    pub sink: Box<dyn Sink>,
    pub embed_batch_size: usize,
}

pub fn build_pipeline(cfg: &PipelineConfig) -> Result<BuiltPipeline> {
    // Build source
    let source: Box<dyn Source> = match &cfg.source {
        llmpipe_config::SourceConfig::Filesystem(fs_cfg) => {
            let src = FilesystemSource::new(
                &fs_cfg.path,
                &fs_cfg.glob,
                &fs_cfg.ignore_patterns,
                fs_cfg.recursive,
            )
            .map_err(|e| anyhow!("failed to build filesystem source: {}", e))?;
            Box::new(src)
        }
    };

    let mut transforms: Vec<Box<dyn Transform>> = Vec::new();
    let mut chunker: Option<Box<dyn Chunker>> = None;
    let mut embedder: Option<Box<dyn Embedder>> = None;
    let mut sink: Option<Box<dyn Sink>> = None;
    let mut embed_batch_size = 32usize;

    for step in &cfg.steps {
        match step {
            StepConfig::Parser(p) => {
                transforms.push(Box::new(AutoParser::new(&p.format)));
            }

            StepConfig::Normalizer(n) => {
                transforms.push(Box::new(TextNormalizer {
                    collapse_whitespace: n.collapse_whitespace,
                    unicode_nfc: n.unicode_nfc,
                    strip_control_chars: n.strip_control_chars,
                }));
            }

            StepConfig::Chunker(c) => {
                chunker = Some(match c.strategy {
                    ChunkerStrategy::TokenAware => {
                        let ch = TokenAwareChunker::new(c.max_tokens, c.overlap, &c.encoding)
                            .map_err(|e| anyhow!("chunker error: {}", e))?;
                        Box::new(ch)
                    }
                    ChunkerStrategy::Char => Box::new(CharChunker::new(c.max_chars, c.overlap)),
                });
            }

            StepConfig::Embedder(e) => {
                embed_batch_size = e.batch_size;
                let dimensions = std::env::var("LLMPIPE_EMBED_DIMENSIONS")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(1536usize);

                let api_key = std::env::var(&e.api_key_env).unwrap_or_default();

                let emb = OpenAICompatibleEmbedder::new(
                    &e.base_url,
                    &e.model,
                    api_key,
                    dimensions,
                )
                .map_err(|e| anyhow!("embedder error: {}", e))?;
                embedder = Some(Box::new(emb));
            }

            StepConfig::Sink(s) => {
                sink = Some(build_sink(s)?);
            }

            StepConfig::Wasm(_) => {
                return Err(anyhow!(
                    "WASM plugins are not supported in this build (Phase 8)"
                ));
            }
        }
    }

    let chunker = chunker.ok_or_else(|| anyhow!("pipeline has no chunker step"))?;
    let sink = sink.ok_or_else(|| anyhow!("pipeline has no sink step"))?;

    Ok(BuiltPipeline {
        source,
        transforms,
        chunker,
        embedder,
        sink,
        embed_batch_size,
    })
}

fn build_sink(s: &SinkStepConfig) -> Result<Box<dyn Sink>> {
    match s.backend {
        SinkBackend::Console => Ok(Box::new(ConsoleSink)),

        SinkBackend::JsonFile => {
            let path = s
                .output_path
                .as_deref()
                .ok_or_else(|| anyhow!("json_file sink requires 'output_path'"))?;
            Ok(Box::new(JsonFileSink::new(path)))
        }

        SinkBackend::Qdrant => {
            let url = s
                .url
                .as_deref()
                .ok_or_else(|| anyhow!("qdrant sink requires 'url'"))?;
            let collection = s
                .collection
                .as_deref()
                .ok_or_else(|| anyhow!("qdrant sink requires 'collection'"))?;
            let dimensions = std::env::var("LLMPIPE_EMBED_DIMENSIONS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(1536u64);

            Ok(Box::new(
                QdrantSink::new(url, collection, dimensions)
                    .map_err(|e| anyhow!("qdrant sink error: {}", e))?,
            ))
        }
    }
}
