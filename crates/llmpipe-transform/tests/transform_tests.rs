use llmpipe_core::{Document, Transform};
use llmpipe_transform::{AutoParser, TextNormalizer};

fn doc_with_content(content: &str, mime: &str) -> Document {
    Document::new("test.file", mime).with_content(content)
}

#[tokio::test]
async fn test_html_strips_script_and_style() {
    let html = r#"<html><head><style>body{color:red}</style><script>alert(1)</script></head><body><p>Hello world</p></body></html>"#;
    let doc = doc_with_content(html, "text/html");
    let parser = AutoParser::new("html");
    let result = parser.transform(doc).await.unwrap();
    assert_eq!(result.len(), 1);
    let text = &result[0].content;
    assert!(text.contains("Hello world"), "missing content: {}", text);
    assert!(!text.contains("alert"), "script leaked: {}", text);
    assert!(!text.contains("color:red"), "style leaked: {}", text);
}

#[tokio::test]
async fn test_markdown_to_plain_text() {
    let md = "# Title\n\nSome **bold** text and `code` here.\n\n- item 1\n- item 2";
    let doc = doc_with_content(md, "text/markdown");
    let parser = AutoParser::new("markdown");
    let result = parser.transform(doc).await.unwrap();
    assert_eq!(result.len(), 1);
    let text = &result[0].content;
    assert!(text.contains("Title"), "missing title: {}", text);
    assert!(text.contains("bold"), "missing bold text: {}", text);
    assert!(text.contains("code"), "missing code: {}", text);
    assert!(!text.contains('#'), "markdown syntax leaked: {}", text);
}

#[tokio::test]
async fn test_normalizer_collapses_whitespace() {
    let normalizer = TextNormalizer::default();
    let result = normalizer.normalize("hello   world\t\tthere");
    assert_eq!(result, "hello world there");
}

#[tokio::test]
async fn test_normalizer_preserves_newlines() {
    let normalizer = TextNormalizer::default();
    let result = normalizer.normalize("line1\nline2\n\nline3");
    assert!(result.contains('\n'));
    assert!(result.contains("line1"));
    assert!(result.contains("line2"));
    assert!(result.contains("line3"));
}

#[tokio::test]
async fn test_normalizer_strips_control_chars() {
    let normalizer = TextNormalizer::default();
    let result = normalizer.normalize("hello\x01\x02world");
    assert!(!result.contains('\x01'));
    assert!(!result.contains('\x02'));
    assert!(result.contains("hello"));
    assert!(result.contains("world"));
}

#[tokio::test]
async fn test_normalizer_unicode_nfc() {
    let normalizer = TextNormalizer::default();
    // Combining character sequence (NFD) → should become NFC
    let nfd = "e\u{0301}"; // e + combining acute accent
    let result = normalizer.normalize(nfd);
    assert_eq!(result, "\u{00e9}"); // é in NFC
}
