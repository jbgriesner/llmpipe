use std::io::Write;

use llmpipe_config::load_config;
use tempfile::NamedTempFile;

fn write_yaml(content: &str) -> NamedTempFile {
    let mut f = NamedTempFile::new().unwrap();
    f.write_all(content.as_bytes()).unwrap();
    f
}

const VALID_YAML: &str = r#"
pipeline:
  id: "test-pipeline"
  version: "1.0"

source:
  type: filesystem
  path: ./docs
  glob: "**/*.md"

steps:
  - name: parse
    type: parser
    format: auto

  - name: normalize
    type: normalizer

  - name: chunk
    type: chunker
    strategy: token-aware
    max_tokens: 512
    overlap: 50
    encoding: cl100k_base

  - name: embed
    type: embedder
    provider: openai-compatible
    base_url: "http://localhost:11434"
    model: nomic-embed-text
    batch_size: 32
    api_key_env: OPENAI_API_KEY

  - name: index
    type: sink
    backend: qdrant
    url: "http://localhost:6333"
    collection: docs
"#;

#[test]
fn test_parse_valid_yaml() {
    let f = write_yaml(VALID_YAML);
    let cfg = load_config(f.path()).expect("should parse valid YAML");
    assert_eq!(cfg.pipeline.id, "test-pipeline");
    assert_eq!(cfg.steps.len(), 5);
}

#[test]
fn test_env_var_interpolation() {
    std::env::set_var("TEST_BASE_URL", "http://my-server:8080");

    let yaml = VALID_YAML.replace("http://localhost:11434", "${TEST_BASE_URL}");
    let f = write_yaml(&yaml);
    let cfg = load_config(f.path()).expect("should interpolate env var");

    if let llmpipe_config::StepConfig::Embedder(e) = &cfg.steps[3] {
        assert_eq!(e.base_url, "http://my-server:8080");
    } else {
        panic!("expected embedder step at index 3");
    }
}

#[test]
fn test_reject_empty_id() {
    let yaml = VALID_YAML.replace(r#"id: "test-pipeline""#, r#"id: """#);
    let f = write_yaml(&yaml);
    let err = load_config(f.path()).expect_err("should reject empty id");
    assert!(err.to_string().contains("id must not be empty"));
}

#[test]
fn test_reject_sink_before_embedder() {
    let yaml = r#"
pipeline:
  id: "bad-pipeline"
  version: "1.0"

source:
  type: filesystem
  path: ./docs
  glob: "**/*.md"

steps:
  - name: parse
    type: parser
    format: auto

  - name: index
    type: sink
    backend: qdrant
    url: "http://localhost:6333"
    collection: docs
"#;
    let f = write_yaml(yaml);
    let err = load_config(f.path()).expect_err("should reject sink before embedder");
    assert!(err.to_string().contains("must come after an embedder"));
}
