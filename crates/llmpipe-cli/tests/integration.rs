use std::io::Write;

use assert_cmd::Command;
use mockito::Server;
use serde_json::json;
use tempfile::{NamedTempFile, TempDir};

fn write_config(content: &str) -> NamedTempFile {
    let mut f = NamedTempFile::with_suffix(".yaml").unwrap();
    f.write_all(content.as_bytes()).unwrap();
    f
}

fn validate_config(yaml: &str) -> assert_cmd::assert::Assert {
    let f = write_config(yaml);
    Command::cargo_bin("llmpipe")
        .unwrap()
        .args(["validate", f.path().to_str().unwrap()])
        .assert()
}

const VALID_YAML_CONSOLE: &str = r#"
pipeline:
  id: "test-pipeline"
  version: "1.0"

source:
  type: filesystem
  path: /tmp
  glob: "*.md"

steps:
  - name: parse
    type: parser
    format: auto

  - name: chunk
    type: chunker
    strategy: token-aware
    max_tokens: 128
    overlap: 16
    encoding: cl100k_base

  - name: index
    type: sink
    backend: console
"#;

#[test]
fn test_validate_valid_config() {
    validate_config(VALID_YAML_CONSOLE).success();
}

#[test]
fn test_validate_invalid_config() {
    let yaml = r#"
pipeline:
  id: ""
  version: "1.0"
source:
  type: filesystem
  path: /tmp
  glob: "*.txt"
steps:
  - name: chunk
    type: chunker
    strategy: token-aware
    max_tokens: 128
    overlap: 16
    encoding: cl100k_base
  - name: index
    type: sink
    backend: console
"#;
    validate_config(yaml).failure();
}

#[test]
fn test_run_dry_run() {
    let f = write_config(VALID_YAML_CONSOLE);
    Command::cargo_bin("llmpipe")
        .unwrap()
        .args(["run", f.path().to_str().unwrap(), "--dry-run"])
        .assert()
        .success();
}

#[test]
fn test_plugins_list() {
    Command::cargo_bin("llmpipe")
        .unwrap()
        .args(["plugins", "list"])
        .assert()
        .success();
}

#[tokio::test]
async fn test_run_with_mock_embedder_and_json_sink() {
    let mut server = Server::new_async().await;

    let _mock = server
        .mock("POST", "/embeddings")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            json!({
                "data": [
                    { "index": 0, "embedding": vec![0.1f32; 8] }
                ]
            })
            .to_string(),
        )
        .expect_at_least(1)
        .create_async()
        .await;

    let docs_dir = TempDir::new().unwrap();
    std::fs::write(docs_dir.path().join("test.md"), "# Hello\n\nThis is a test document with enough content to be chunked properly.").unwrap();

    let output_file = NamedTempFile::with_suffix(".ndjson").unwrap();

    let base_url = server.url();
    let output_path = output_file.path().to_str().unwrap().to_string();
    let docs_path = docs_dir.path().to_str().unwrap().to_string();

    let yaml = format!(
        r#"
pipeline:
  id: "integration-test"
  version: "1.0"

source:
  type: filesystem
  path: {docs_path}
  glob: "**/*.md"

steps:
  - name: parse
    type: parser
    format: auto

  - name: chunk
    type: chunker
    strategy: token-aware
    max_tokens: 128
    overlap: 16
    encoding: cl100k_base

  - name: embed
    type: embedder
    provider: openai-compatible
    base_url: "{base_url}"
    model: test-model
    batch_size: 8
    api_key_env: DUMMY_API_KEY

  - name: index
    type: sink
    backend: json_file
    output_path: "{output_path}"
"#
    );

    std::env::set_var("DUMMY_API_KEY", "dummy");
    std::env::set_var("LLMPIPE_EMBED_DIMENSIONS", "8");

    let f = write_config(&yaml);
    Command::cargo_bin("llmpipe")
        .unwrap()
        .args(["run", f.path().to_str().unwrap(), "-v"])
        .assert()
        .success();

    let content = std::fs::read_to_string(output_file.path()).unwrap();
    assert!(!content.is_empty(), "output file should not be empty");

    for line in content.lines() {
        let parsed: serde_json::Value = serde_json::from_str(line).unwrap();
        assert!(parsed.get("id").is_some());
        assert!(parsed.get("embedding").is_some());
    }
}
