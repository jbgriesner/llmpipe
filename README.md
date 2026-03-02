# llmpipe

A modular data ingestion and transformation pipeline engine for LLMs.

Reads files, parses them, splits them into token-aware chunks, generates embeddings via any OpenAI-compatible API, and indexes them into Qdrant (or writes to JSON/console).

## Quick Start

```bash
# Validate a config
llmpipe validate pipeline.yaml

# Run the pipeline
OPENAI_API_KEY=sk-... \
OPENAI_BASE_URL=https://api.openai.com/v1 \
llmpipe run pipeline.yaml

# Verbose output
llmpipe run pipeline.yaml -vv

# Dry-run (no data written)
llmpipe run pipeline.yaml --dry-run

# JSON logs (for log aggregators)
llmpipe run pipeline.yaml --json-logs
```

## Configuration

The pipeline is described in a YAML file. Values of the form `${VAR}` are interpolated from the environment.

```yaml
pipeline:
  id: "docs-rag"
  version: "1.0"

source:
  type: filesystem
  path: ./docs
  glob: "**/*.{md,html,txt}"
  recursive: true

steps:
  - name: parse
    type: parser
    format: auto          # auto | html | markdown | pdf

  - name: normalize
    type: normalizer

  - name: chunk
    type: chunker
    strategy: token-aware # token-aware | char
    max_tokens: 512
    overlap: 50
    encoding: cl100k_base # cl100k_base | o200k_base | p50k_base

  - name: embed
    type: embedder
    provider: openai-compatible
    base_url: "${OPENAI_BASE_URL}"
    model: text-embedding-ada-002
    batch_size: 32
    api_key_env: OPENAI_API_KEY

  - name: index
    type: sink
    backend: qdrant        # qdrant | json_file | console
    url: "http://localhost:6333"
    collection: docs
```

### Source `filesystem`

| Field | Default | Description |
|---|---|---|
| `path` | — | Root directory |
| `glob` | `**/*` | Glob filter (e.g. `**/*.{md,pdf}`) |
| `ignore_patterns` | `[]` | Patterns to exclude (e.g. `["*.log", ".git"]`) |
| `recursive` | `true` | Recurse into subdirectories |

### Step `parser`

Detects the file type automatically by MIME (`format: auto`) or forces a specific parser:

| Format | Parser |
|---|---|
| `auto` | Dispatch by MIME type |
| `html` | Extracts text, strips `<script>`, `<style>`, `<noscript>` |
| `markdown` | Converts to plain text (headings, bold, code, lists) |
| `pdf` | Extracts text via `pdf-extract` |

### Step `normalizer`

| Field | Default | Description |
|---|---|---|
| `collapse_whitespace` | `true` | Collapse runs of spaces and tabs |
| `unicode_nfc` | `true` | Unicode NFC normalization |
| `strip_control_chars` | `true` | Remove control characters |

### Step `chunker`

| Field | Default | Description |
|---|---|---|
| `strategy` | `token-aware` | `token-aware` or `char` |
| `max_tokens` | `512` | Maximum chunk size (tokens) |
| `overlap` | `50` | Overlap between consecutive chunks (tokens) |
| `encoding` | `cl100k_base` | tiktoken encoding |
| `max_chars` | `2000` | Maximum chunk size when `strategy: char` |

### Step `embedder`

| Field | Default | Description |
|---|---|---|
| `provider` | `openai-compatible` | Only supported provider |
| `base_url` | — | API base URL (e.g. `https://api.openai.com/v1`) |
| `model` | — | Embedding model name |
| `batch_size` | `32` | Number of texts per API request |
| `api_key_env` | `OPENAI_API_KEY` | Environment variable holding the API key |

The `LLMPIPE_EMBED_DIMENSIONS` environment variable controls the vector dimension (default: `1536`).

### Step `sink`

| Backend | Required fields | Description |
|---|---|---|
| `console` | — | Prints chunks to stdout |
| `json_file` | `output_path` | Writes NDJSON (one chunk per line) |
| `qdrant` | `url`, `collection` | Upserts into Qdrant (creates the collection if absent) |

## Deployment Examples

### With Ollama (local)

```bash
OPENAI_BASE_URL=http://localhost:11434/v1 \
OPENAI_API_KEY=ollama \
LLMPIPE_EMBED_DIMENSIONS=768 \
llmpipe run pipeline.yaml -v
```

### With OpenAI

```bash
OPENAI_BASE_URL=https://api.openai.com/v1 \
OPENAI_API_KEY=sk-... \
llmpipe run pipeline.yaml
```

### JSON sink for debugging (no Qdrant required)

```yaml
  - name: index
    type: sink
    backend: json_file
    output_path: ./output.ndjson
```

## Code Map

```
crates/
├── llmpipe-core/       # Types (Document, Chunk, Embedding) + traits (Source, Transform, Chunker, Embedder, Sink)
├── llmpipe-config/     # YAML config parsing and validation
├── llmpipe-ingest/     # FilesystemSource
├── llmpipe-transform/  # HTML/MD/PDF parsers + TextNormalizer
├── llmpipe-chunk/      # TokenAwareChunker + CharChunker
├── llmpipe-embed/      # OpenAICompatibleEmbedder (with exponential retry)
├── llmpipe-sink/       # QdrantSink, JsonFileSink, ConsoleSink
└── llmpipe-cli/        # `llmpipe` binary
```

## Tests

```bash
# Full test suite
cargo test

# Per crate
cargo test -p llmpipe-core
cargo test -p llmpipe-config
cargo test -p llmpipe-chunk
cargo test -p llmpipe-transform
cargo test -p llmpipe-embed
cargo test -p llmpipe-sink

# CLI integration tests (includes a mock embed server)
cargo test -p llmpipe-cli
```

## Roadmap

- [x] Phase 1 — Core types + YAML config
- [x] Phase 2 — Filesystem source
- [x] Phase 3 — HTML / Markdown / PDF parsers + normalizer
- [x] Phase 4 — Token-aware chunker (tiktoken)
- [x] Phase 5 — OpenAI-compatible embedder
- [x] Phase 6 — Qdrant / JSON / console sinks
- [x] Phase 7 — CLI `llmpipe run / validate`
- [ ] Phase 8 — WASM plugins (Wasmtime + WIT interface)
- [ ] Phase 9 — HTTP service (Axum)
