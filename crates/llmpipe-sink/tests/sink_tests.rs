use llmpipe_core::{Chunk, Embedding, Sink};
use llmpipe_sink::JsonFileSink;
use tempfile::NamedTempFile;
use uuid::Uuid;

fn make_chunk(content: &str) -> Chunk {
    let mut chunk = Chunk::new(Uuid::new_v4(), 0, content, 10);
    chunk.embedding = Some(Embedding::new(vec![0.1, 0.2, 0.3], "test-model"));
    chunk
}

#[tokio::test]
async fn test_json_sink_writes_ndjson() {
    let file = NamedTempFile::new().unwrap();
    let sink = JsonFileSink::new(file.path());
    sink.init().await.unwrap();

    let chunks = vec![
        make_chunk("hello world"),
        make_chunk("second chunk"),
    ];
    sink.write(&chunks).await.unwrap();
    sink.flush().await.unwrap();

    let content = std::fs::read_to_string(file.path()).unwrap();
    let lines: Vec<&str> = content.lines().collect();
    assert_eq!(lines.len(), 2, "expected 2 NDJSON lines");

    for line in &lines {
        let parsed: serde_json::Value = serde_json::from_str(line)
            .expect("each line should be valid JSON");
        assert!(parsed.get("id").is_some());
        assert!(parsed.get("content").is_some());
    }
}

#[tokio::test]
async fn test_json_sink_appends_on_multiple_writes() {
    let file = NamedTempFile::new().unwrap();
    let sink = JsonFileSink::new(file.path());
    sink.init().await.unwrap();

    sink.write(&[make_chunk("first")]).await.unwrap();
    sink.write(&[make_chunk("second")]).await.unwrap();
    sink.flush().await.unwrap();

    let content = std::fs::read_to_string(file.path()).unwrap();
    assert_eq!(content.lines().count(), 2);
}
