use std::io;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum PipelineError {
    #[error("source error: {0}")]
    Source(String),

    #[error("parse error (mime: {mime_type}): {message}")]
    Parse { mime_type: String, message: String },

    #[error("transform error (step: {step}): {message}")]
    Transform { step: String, message: String },

    #[error("chunk error: {0}")]
    Chunk(String),

    #[error("embed error: {0}")]
    Embed(String),

    #[error("sink error: {0}")]
    Sink(String),

    #[error("config error: {0}")]
    Config(String),

    #[error("WASM plugin error (plugin: {plugin}): {message}")]
    WasmPlugin { plugin: String, message: String },

    #[error("I/O error: {0}")]
    Io(#[from] io::Error),
}

pub type Result<T> = std::result::Result<T, PipelineError>;
