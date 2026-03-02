use llmpipe_core::Embedder;
use llmpipe_embed::OpenAICompatibleEmbedder;
use mockito::Server;
use serde_json::json;

#[tokio::test]
async fn test_embed_basic() {
    let mut server = Server::new_async().await;

    let mock = server
        .mock("POST", "/embeddings")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            json!({
                "data": [
                    { "index": 0, "embedding": [0.1_f32, 0.2, 0.3] },
                    { "index": 1, "embedding": [0.4_f32, 0.5, 0.6] }
                ]
            })
            .to_string(),
        )
        .create_async()
        .await;

    let embedder = OpenAICompatibleEmbedder::new(
        server.url(),
        "test-model",
        "test-key",
        3,
    )
    .unwrap();

    let texts = vec!["hello".to_string(), "world".to_string()];
    let embeddings = embedder.embed(&texts).await.unwrap();

    assert_eq!(embeddings.len(), 2);
    assert_eq!(embeddings[0].vector, vec![0.1, 0.2, 0.3]);
    assert_eq!(embeddings[1].vector, vec![0.4, 0.5, 0.6]);

    mock.assert_async().await;
}

#[tokio::test]
async fn test_embed_order_guaranteed() {
    let mut server = Server::new_async().await;

    // Return in reverse order (index 1 before index 0)
    let mock = server
        .mock("POST", "/embeddings")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            json!({
                "data": [
                    { "index": 1, "embedding": [0.9_f32, 0.9, 0.9] },
                    { "index": 0, "embedding": [0.1_f32, 0.1, 0.1] }
                ]
            })
            .to_string(),
        )
        .create_async()
        .await;

    let embedder = OpenAICompatibleEmbedder::new(
        server.url(),
        "test-model",
        "test-key",
        3,
    )
    .unwrap();

    let texts = vec!["first".to_string(), "second".to_string()];
    let embeddings = embedder.embed(&texts).await.unwrap();

    // Should be sorted by index
    assert_eq!(embeddings[0].vector, vec![0.1, 0.1, 0.1]);
    assert_eq!(embeddings[1].vector, vec![0.9, 0.9, 0.9]);

    mock.assert_async().await;
}

#[tokio::test]
async fn test_embed_empty_input() {
    let embedder = OpenAICompatibleEmbedder::new(
        "http://localhost:99999",
        "test-model",
        "test-key",
        3,
    )
    .unwrap();

    let result = embedder.embed(&[]).await.unwrap();
    assert!(result.is_empty());
}
