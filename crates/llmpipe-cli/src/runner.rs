use anyhow::Result;
use indicatif::{MultiProgress, ProgressBar, ProgressStyle};
use tokio_stream::StreamExt;
use tracing::{error, info, warn};


use crate::builder::BuiltPipeline;

pub async fn run_pipeline(pipeline: BuiltPipeline, dry_run: bool) -> Result<()> {
    let mp = MultiProgress::new();

    let doc_pb = mp.add(ProgressBar::new_spinner());
    doc_pb.set_style(
        ProgressStyle::default_spinner()
            .template("{spinner:.green} {msg} [{elapsed_precise}]")
            .unwrap(),
    );
    doc_pb.set_message("Processing documents...");

    let chunk_pb = mp.add(ProgressBar::new_spinner());
    chunk_pb.set_style(
        ProgressStyle::default_spinner()
            .template("{spinner:.cyan} {msg}")
            .unwrap(),
    );
    chunk_pb.set_message("Chunks: 0");

    let embed_pb = mp.add(ProgressBar::new_spinner());
    embed_pb.set_style(
        ProgressStyle::default_spinner()
            .template("{spinner:.yellow} {msg}")
            .unwrap(),
    );
    embed_pb.set_message("Embeddings: 0");

    if !dry_run {
        pipeline
            .sink
            .init()
            .await
            .map_err(|e| anyhow::anyhow!("sink init failed: {}", e))?;
    }

    let mut stream = pipeline
        .source
        .stream()
        .await
        .map_err(|e| anyhow::anyhow!("source stream failed: {}", e))?;

    let mut chunk_buffer: Vec<llmpipe_core::Chunk> = Vec::new();
    let mut total_docs = 0usize;
    let mut total_chunks = 0usize;
    let mut total_embeddings = 0usize;

    while let Some(doc_result) = stream.next().await {
        let doc = match doc_result {
            Ok(d) => d,
            Err(e) => {
                warn!("error reading document: {}", e);
                continue;
            }
        };

        total_docs += 1;
        doc_pb.set_message(format!(
            "Documents: {} | {}",
            total_docs,
            doc.source_path
        ));
        doc_pb.tick();

        // Apply transforms
        let mut docs = vec![doc];
        for transform in &pipeline.transforms {
            let mut next_docs = Vec::new();
            for d in docs {
                match transform.transform(d).await {
                    Ok(transformed) => next_docs.extend(transformed),
                    Err(e) => {
                        warn!("transform '{}' failed: {}", transform.name(), e);
                    }
                }
            }
            docs = next_docs;
        }

        // Chunk each transformed document
        for doc in docs {
            if doc.content.is_empty() {
                continue;
            }

            match pipeline.chunker.chunk(&doc).await {
                Ok(chunks) => {
                    total_chunks += chunks.len();
                    chunk_pb.set_message(format!("Chunks: {}", total_chunks));
                    chunk_pb.tick();
                    chunk_buffer.extend(chunks);
                }
                Err(e) => {
                    warn!("chunking failed for {}: {}", doc.source_path, e);
                }
            }
        }

        // Flush batch when buffer reaches batch_size
        while chunk_buffer.len() >= pipeline.embed_batch_size {
            let batch: Vec<_> = chunk_buffer.drain(..pipeline.embed_batch_size).collect();
            flush_batch(
                batch,
                &pipeline,
                dry_run,
                &mut total_embeddings,
                &embed_pb,
            )
            .await?;
        }
    }

    // Flush remaining chunks
    if !chunk_buffer.is_empty() {
        let remaining = std::mem::take(&mut chunk_buffer);
        flush_batch(
            remaining,
            &pipeline,
            dry_run,
            &mut total_embeddings,
            &embed_pb,
        )
        .await?;
    }

    if !dry_run {
        pipeline
            .sink
            .flush()
            .await
            .map_err(|e| anyhow::anyhow!("sink flush failed: {}", e))?;
    }

    doc_pb.finish_with_message(format!("Done! {} documents processed", total_docs));
    chunk_pb.finish_with_message(format!("{} chunks produced", total_chunks));
    embed_pb.finish_with_message(format!("{} embeddings generated", total_embeddings));

    info!(
        docs = total_docs,
        chunks = total_chunks,
        embeddings = total_embeddings,
        "pipeline complete"
    );

    Ok(())
}

async fn flush_batch(
    mut batch: Vec<llmpipe_core::Chunk>,
    pipeline: &BuiltPipeline,
    dry_run: bool,
    total_embeddings: &mut usize,
    embed_pb: &ProgressBar,
) -> Result<()> {
    if dry_run {
        info!("[dry-run] would embed {} chunks", batch.len());
        return Ok(());
    }

    if let Some(embedder) = &pipeline.embedder {
        let texts: Vec<String> = batch.iter().map(|c| c.content.clone()).collect();

        match embedder.embed(&texts).await {
            Ok(embeddings) => {
                *total_embeddings += embeddings.len();
                embed_pb.set_message(format!("Embeddings: {}", total_embeddings));
                embed_pb.tick();

                for (chunk, emb) in batch.iter_mut().zip(embeddings.into_iter()) {
                    chunk.embedding = Some(emb);
                }
            }
            Err(e) => {
                error!("embedding batch failed: {}", e);
                return Err(anyhow::anyhow!("embed error: {}", e));
            }
        }
    }

    pipeline
        .sink
        .write(&batch)
        .await
        .map_err(|e| anyhow::anyhow!("sink write failed: {}", e))?;

    Ok(())
}
