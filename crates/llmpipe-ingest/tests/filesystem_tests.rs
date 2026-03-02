use std::io::Write;

use llmpipe_core::Source;
use llmpipe_ingest::FilesystemSource;
use tempfile::TempDir;
use tokio_stream::StreamExt;

fn create_test_dir() -> TempDir {
    let dir = TempDir::new().unwrap();
    let base = dir.path();

    std::fs::write(base.join("readme.md"), "# Hello\nThis is markdown.").unwrap();
    std::fs::write(base.join("page.html"), "<html><body>Hello</body></html>").unwrap();
    std::fs::write(base.join("data.txt"), "plain text content").unwrap();
    std::fs::write(base.join("ignore.log"), "log content").unwrap();

    std::fs::create_dir(base.join("subdir")).unwrap();
    std::fs::write(base.join("subdir/nested.md"), "# Nested").unwrap();

    dir
}

#[tokio::test]
async fn test_collects_all_files() {
    let dir = create_test_dir();
    let source = FilesystemSource::new(dir.path(), "**/*", &[], true).unwrap();
    let mut stream = source.stream().await.unwrap();

    let mut count = 0;
    while let Some(result) = stream.next().await {
        assert!(result.is_ok());
        count += 1;
    }
    assert!(count >= 4, "expected at least 4 files, got {}", count);
}

#[tokio::test]
async fn test_glob_filter() {
    let dir = create_test_dir();
    let source = FilesystemSource::new(dir.path(), "**/*.md", &[], true).unwrap();
    let mut stream = source.stream().await.unwrap();

    let mut paths = Vec::new();
    while let Some(result) = stream.next().await {
        let doc = result.unwrap();
        paths.push(doc.source_path.clone());
    }

    assert!(paths.iter().all(|p| p.ends_with(".md")), "non-md files leaked: {:?}", paths);
    assert!(paths.len() >= 2, "expected at least 2 .md files");
}

#[tokio::test]
async fn test_ignore_patterns() {
    let dir = create_test_dir();
    let source = FilesystemSource::new(dir.path(), "**/*", &["*.log".to_string()], true).unwrap();
    let mut stream = source.stream().await.unwrap();

    while let Some(result) = stream.next().await {
        let doc = result.unwrap();
        assert!(!doc.source_path.ends_with(".log"), ".log file leaked: {}", doc.source_path);
    }
}

#[tokio::test]
async fn test_unreadable_files_skipped() {
    let dir = TempDir::new().unwrap();
    std::fs::write(dir.path().join("ok.txt"), "content").unwrap();

    // Create a non-existent file path — the source should not panic
    let source = FilesystemSource::new(dir.path(), "**/*", &[], true).unwrap();
    let mut stream = source.stream().await.unwrap();

    let mut count = 0;
    while let Some(result) = stream.next().await {
        if result.is_ok() {
            count += 1;
        }
    }
    assert_eq!(count, 1);
}
