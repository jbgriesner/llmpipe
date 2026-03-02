use std::path::PathBuf;
use std::sync::Arc;

use async_trait::async_trait;
use glob::Pattern;
use tokio::sync::mpsc;
use tokio_stream::wrappers::ReceiverStream;
use tracing::{debug, warn};

use llmpipe_core::{Document, DocumentStream, PipelineError, Result, Source};

pub struct FilesystemSource {
    root: PathBuf,
    glob_pattern: String,
    ignore_patterns: Vec<Pattern>,
    recursive: bool,
}

impl FilesystemSource {
    pub fn new(
        root: impl Into<PathBuf>,
        glob_pattern: impl Into<String>,
        ignore_patterns: &[String],
        recursive: bool,
    ) -> Result<Self> {
        let ignore_patterns = ignore_patterns
            .iter()
            .filter_map(|p| match Pattern::new(p) {
                Ok(pat) => Some(pat),
                Err(e) => {
                    warn!("invalid ignore pattern '{}': {}", p, e);
                    None
                }
            })
            .collect();

        Ok(Self {
            root: root.into(),
            glob_pattern: glob_pattern.into(),
            ignore_patterns,
            recursive,
        })
    }

    fn matches_glob(&self, path: &std::path::Path) -> bool {
        let pat = match Pattern::new(&self.glob_pattern) {
            Ok(p) => p,
            Err(_) => return false,
        };
        let path_str = path.to_string_lossy();
        // Match against full path or just filename
        pat.matches(&path_str) || pat.matches(&path.file_name().unwrap_or_default().to_string_lossy())
    }

    fn is_ignored(&self, path: &std::path::Path) -> bool {
        let path_str = path.to_string_lossy();
        let file_name = path.file_name().unwrap_or_default().to_string_lossy();
        self.ignore_patterns.iter().any(|pat| {
            pat.matches(&path_str) || pat.matches(&file_name)
        })
    }
}

#[async_trait]
impl Source for FilesystemSource {
    async fn stream(&self) -> Result<DocumentStream> {
        let root = self.root.clone();
        let glob_pattern = self.glob_pattern.clone();
        let ignore_patterns = self.ignore_patterns.clone();
        let recursive = self.recursive;

        let (tx, rx) = mpsc::channel::<Result<Document>>(64);

        tokio::task::spawn_blocking(move || {
            let walker = walkdir::WalkDir::new(&root)
                .max_depth(if recursive { usize::MAX } else { 1 })
                .follow_links(true);

            let glob_pat = match Pattern::new(&glob_pattern) {
                Ok(p) => p,
                Err(e) => {
                    let _ = tx.blocking_send(Err(PipelineError::Source(format!(
                        "invalid glob pattern '{}': {}", glob_pattern, e
                    ))));
                    return;
                }
            };

            for entry in walker.into_iter().filter_map(|e| e.ok()) {
                let path = entry.path();

                if !path.is_file() {
                    continue;
                }

                // Check ignore patterns
                let path_str = path.to_string_lossy();
                let file_name = path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy();

                if ignore_patterns.iter().any(|pat| {
                    pat.matches(&path_str) || pat.matches(&file_name)
                }) {
                    debug!("ignoring: {}", path.display());
                    continue;
                }

                // Check glob
                let relative = path.strip_prefix(&root).unwrap_or(path);
                let rel_str = relative.to_string_lossy();
                if !glob_pat.matches(&rel_str)
                    && !glob_pat.matches(&file_name)
                    && !glob_matches_path(&glob_pat, &rel_str)
                {
                    continue;
                }

                let mime = mime_guess::from_path(path)
                    .first_or_octet_stream()
                    .to_string();

                debug!("ingesting: {} ({})", path.display(), mime);

                let is_binary = is_binary_mime(&mime);
                let doc = if is_binary {
                    match std::fs::read(path) {
                        Ok(bytes) => Document::new(path.to_string_lossy().to_string(), mime)
                            .with_raw_bytes(bytes),
                        Err(e) => {
                            warn!("failed to read binary file {}: {}", path.display(), e);
                            continue;
                        }
                    }
                } else {
                    match std::fs::read_to_string(path) {
                        Ok(content) => {
                            Document::new(path.to_string_lossy().to_string(), mime)
                                .with_content(content)
                        }
                        Err(e) => {
                            warn!("failed to read file {}: {}", path.display(), e);
                            continue;
                        }
                    }
                };

                if tx.blocking_send(Ok(doc)).is_err() {
                    break;
                }
            }
        });

        Ok(Box::pin(ReceiverStream::new(rx)))
    }
}

fn is_binary_mime(mime: &str) -> bool {
    mime.starts_with("application/pdf")
        || mime.starts_with("application/octet-stream")
        || (!mime.starts_with("text/") && !mime.contains("json") && !mime.contains("xml") && !mime.contains("svg"))
}

/// Check if a glob pattern (potentially with **) matches a path string.
fn glob_matches_path(pat: &Pattern, path: &str) -> bool {
    // Also try matching the pattern against path components
    pat.matches_with(
        path,
        glob::MatchOptions {
            case_sensitive: true,
            require_literal_separator: false,
            require_literal_leading_dot: false,
        },
    )
}
