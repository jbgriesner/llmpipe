use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineConfig {
    pub pipeline: PipelineMeta,
    pub source: SourceConfig,
    pub steps: Vec<StepConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineMeta {
    pub id: String,
    pub version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SourceConfig {
    Filesystem(FilesystemSourceConfig),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilesystemSourceConfig {
    pub path: String,
    #[serde(default = "default_glob")]
    pub glob: String,
    #[serde(default)]
    pub ignore_patterns: Vec<String>,
    #[serde(default = "default_true")]
    pub recursive: bool,
}

fn default_glob() -> String {
    "**/*".to_string()
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum StepConfig {
    Parser(ParserStepConfig),
    Normalizer(NormalizerStepConfig),
    Chunker(ChunkerStepConfig),
    Embedder(EmbedderStepConfig),
    Sink(SinkStepConfig),
    Wasm(WasmStepConfig),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParserStepConfig {
    pub name: String,
    #[serde(default = "default_auto")]
    pub format: String,
}

fn default_auto() -> String {
    "auto".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NormalizerStepConfig {
    pub name: String,
    #[serde(default = "default_true")]
    pub collapse_whitespace: bool,
    #[serde(default = "default_true")]
    pub unicode_nfc: bool,
    #[serde(default = "default_true")]
    pub strip_control_chars: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChunkerStepConfig {
    pub name: String,
    #[serde(default = "default_strategy")]
    pub strategy: ChunkerStrategy,
    #[serde(default = "default_max_tokens")]
    pub max_tokens: usize,
    #[serde(default = "default_overlap")]
    pub overlap: usize,
    #[serde(default = "default_encoding")]
    pub encoding: String,
    /// Used as max_chars when strategy is char
    #[serde(default = "default_max_chars")]
    pub max_chars: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "kebab-case")]
pub enum ChunkerStrategy {
    TokenAware,
    Char,
}

fn default_strategy() -> ChunkerStrategy {
    ChunkerStrategy::TokenAware
}

fn default_max_tokens() -> usize {
    512
}

fn default_overlap() -> usize {
    50
}

fn default_encoding() -> String {
    "cl100k_base".to_string()
}

fn default_max_chars() -> usize {
    2000
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmbedderStepConfig {
    pub name: String,
    #[serde(default = "default_provider")]
    pub provider: String,
    pub base_url: String,
    pub model: String,
    #[serde(default = "default_batch_size")]
    pub batch_size: usize,
    #[serde(default = "default_api_key_env")]
    pub api_key_env: String,
}

fn default_provider() -> String {
    "openai-compatible".to_string()
}

fn default_batch_size() -> usize {
    32
}

fn default_api_key_env() -> String {
    "OPENAI_API_KEY".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SinkStepConfig {
    pub name: String,
    pub backend: SinkBackend,
    /// Qdrant URL
    pub url: Option<String>,
    /// Qdrant collection name
    pub collection: Option<String>,
    /// JSON file output path
    pub output_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum SinkBackend {
    Qdrant,
    JsonFile,
    Console,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WasmStepConfig {
    pub name: String,
    pub plugin_path: String,
    #[serde(default)]
    pub config: String,
    #[serde(default = "default_fuel")]
    pub fuel: u64,
    #[serde(default = "default_max_memory")]
    pub max_memory_bytes: usize,
}

fn default_fuel() -> u64 {
    1_000_000_000
}

fn default_max_memory() -> usize {
    64 * 1024 * 1024 // 64MB
}
