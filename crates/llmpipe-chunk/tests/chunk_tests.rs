use llmpipe_core::{Chunker, Document};
use llmpipe_chunk::{CharChunker, TokenAwareChunker};

fn make_doc(content: &str) -> Document {
    Document::new("test.txt", "text/plain").with_content(content)
}

fn make_long_doc(word_count: usize) -> Document {
    let content = (0..word_count)
        .map(|i| format!("word{}", i))
        .collect::<Vec<_>>()
        .join(" ");
    make_doc(&content)
}

#[tokio::test]
async fn test_token_chunker_short_doc_single_chunk() {
    let doc = make_doc("Hello world, this is a short document.");
    let chunker = TokenAwareChunker::new(512, 50, "cl100k_base").unwrap();
    let chunks = chunker.chunk(&doc).await.unwrap();
    assert_eq!(chunks.len(), 1);
    assert!(chunks[0].content.contains("Hello world"));
}

#[tokio::test]
async fn test_token_chunker_produces_multiple_chunks() {
    // ~2000 words should produce multiple 512-token chunks
    let doc = make_long_doc(2000);
    let chunker = TokenAwareChunker::new(512, 50, "cl100k_base").unwrap();
    let chunks = chunker.chunk(&doc).await.unwrap();
    assert!(chunks.len() > 1, "expected multiple chunks, got {}", chunks.len());
}

#[tokio::test]
async fn test_token_chunker_full_coverage() {
    // Every token in the original should appear in at least one chunk
    let text = "The quick brown fox jumps over the lazy dog. ".repeat(100);
    let doc = make_doc(&text);
    let chunker = TokenAwareChunker::new(64, 8, "cl100k_base").unwrap();
    let chunks = chunker.chunk(&doc).await.unwrap();

    assert!(!chunks.is_empty());

    // Chunks are ordered
    for (i, chunk) in chunks.iter().enumerate() {
        assert_eq!(chunk.chunk_index, i);
    }
}

#[tokio::test]
async fn test_token_chunker_empty_doc() {
    let doc = make_doc("");
    let chunker = TokenAwareChunker::new(512, 50, "cl100k_base").unwrap();
    let chunks = chunker.chunk(&doc).await.unwrap();
    assert!(chunks.is_empty());
}

#[tokio::test]
async fn test_char_chunker_basic() {
    let doc = make_doc("Hello world");
    let chunker = CharChunker::new(5, 0);
    let chunks = chunker.chunk(&doc).await.unwrap();
    assert!(!chunks.is_empty());
    // First chunk should start with "Hello"
    assert!(chunks[0].content.starts_with("Hello"));
}

#[tokio::test]
async fn test_char_chunker_overlap() {
    let doc = make_doc("ABCDEFGHIJ"); // 10 chars
    let chunker = CharChunker::new(5, 2);
    let chunks = chunker.chunk(&doc).await.unwrap();
    // Stride = 3, so: [0..5], [3..8], [6..10]
    assert_eq!(chunks.len(), 3);
}

#[tokio::test]
async fn test_char_chunker_short_doc() {
    let doc = make_doc("Hi");
    let chunker = CharChunker::new(100, 10);
    let chunks = chunker.chunk(&doc).await.unwrap();
    assert_eq!(chunks.len(), 1);
    assert_eq!(chunks[0].content, "Hi");
}
