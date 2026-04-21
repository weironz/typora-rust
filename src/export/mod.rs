//! Export functionality for converting documents to various formats

use crate::parser::ast::Document;
use crate::renderer::render_to_html;
use anyhow::{Context, Result};
use std::path::Path;

/// Export format options
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ExportFormat {
    Html,
    Pdf,
    Markdown,
    Text,
    Json,
}

impl ExportFormat {
    /// Get file extension for format
    pub fn extension(&self) -> &str {
        match self {
            ExportFormat::Html => "html",
            ExportFormat::Pdf => "pdf",
            ExportFormat::Markdown => "md",
            ExportFormat::Text => "txt",
            ExportFormat::Json => "json",
        }
    }

    /// Get MIME type for format
    pub fn mime_type(&self) -> &str {
        match self {
            ExportFormat::Html => "text/html",
            ExportFormat::Pdf => "application/pdf",
            ExportFormat::Markdown => "text/markdown",
            ExportFormat::Text => "text/plain",
            ExportFormat::Json => "application/json",
        }
    }
}

/// Export configuration
#[derive(Debug, Clone)]
pub struct ExportConfig {
    pub format: ExportFormat,
    pub include_css: bool,
    pub standalone: bool,
    pub theme_css: Option<String>,
}

impl ExportConfig {
    pub fn new(format: ExportFormat) -> Self {
        Self {
            format,
            include_css: true,
            standalone: true,
            theme_css: None,
        }
    }

    pub fn with_css(mut self, css: impl Into<String>) -> Self {
        self.theme_css = Some(css.into());
        self
    }
}

/// Export a document to string
pub fn export_to_string(document: &Document, config: &ExportConfig) -> Result<String> {
    match config.format {
        ExportFormat::Html => export_to_html(document, config),
        ExportFormat::Markdown => export_to_markdown(document),
        ExportFormat::Text => export_to_text(document),
        ExportFormat::Json => export_to_json(document),
        ExportFormat::Pdf => {
            anyhow::bail!("PDF export requires external tool. Use export_to_pdf with a PDF generator.")
        }
    }
}

/// Export document to HTML
fn export_to_html(document: &Document, config: &ExportConfig) -> Result<String> {
    let content = render_to_html(document);

    if !config.standalone {
        return Ok(content);
    }

    let css = config.theme_css.as_deref().unwrap_or(DEFAULT_EXPORT_CSS);

    let html = format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>{}</title>
    <style>
{}
    </style>
</head>
<body>
{}
</body>
</html>
"#,
        document.title.as_deref().unwrap_or("Document"),
        css,
        content
    );

    Ok(html)
}

/// Export document to Markdown
fn export_to_markdown(document: &Document) -> Result<String> {
    // Reconstruct Markdown from AST
    let mut output = String::new();

    // Add frontmatter if metadata exists
    if !document.metadata.properties.is_empty() {
        output.push_str("---\n");
        let yaml = serde_yaml::to_string(&document.metadata.properties)
            .context("Failed to serialize metadata")?;
        output.push_str(&yaml);
        output.push_str("---\n\n");
    }

    // Convert blocks to Markdown
    for (i, block) in document.children.iter().enumerate() {
        if i > 0 {
            output.push('\n');
        }
        block_to_markdown(&mut output, block)?;
    }

    Ok(output)
}

/// Export document to plain text
fn export_to_text(document: &Document) -> Result<String> {
    let mut output = String::new();

    for block in &document.children {
        block_to_text(&mut output, block);
        output.push('\n');
    }

    Ok(output)
}

/// Export document to JSON
fn export_to_json(document: &Document) -> Result<String> {
    serde_json::to_string_pretty(document).context("Failed to serialize document")
}

/// Convert block to Markdown
fn block_to_markdown(output: &mut String, block: &crate::parser::ast::BlockNode) -> Result<()> {
    use crate::parser::ast::BlockNode;
    use crate::parser::ast::InlineNode;

    match block {
        BlockNode::Paragraph { content, .. } => {
            inline_to_markdown(output, content)?;
        }

        BlockNode::Heading { level, content, .. } => {
            for _ in 0..*level {
                output.push('#');
            }
            output.push(' ');
            inline_to_markdown(output, content)?;
            output.push('\n');
        }

        BlockNode::BlockQuote { children, .. } => {
            for child in children {
                output.push_str("> ");
                block_to_markdown(output, child)?;
            }
        }

        BlockNode::CodeBlock { language, content, .. } => {
            output.push_str("```");
            if let Some(lang) = language {
                output.push_str(lang);
            }
            output.push('\n');
            output.push_str(content);
            if !content.ends_with('\n') {
                output.push('\n');
            }
            output.push_str("```\n");
        }

        BlockNode::OrderedList { start_number, items, .. } => {
            for (i, item) in items.iter().enumerate() {
                let num = *start_number as usize + i;
                output.push_str(&format!("{}. ", num));
                // Simplified: just use first block of item
                if let Some(first) = item.children.first() {
                    block_to_markdown(output, first)?;
                }
            }
        }

        BlockNode::UnorderedList { items, .. } => {
            for item in items {
                output.push_str("- ");
                if let Some(first) = item.children.first() {
                    block_to_markdown(output, first)?;
                }
            }
        }

        BlockNode::TaskList { items, .. } => {
            for item in items {
                let check = if item.checked { "[x]" } else { "[ ]" };
                output.push_str(&format!("- {} ", check));
                if let Some(first) = item.content.first() {
                    block_to_markdown(output, first)?;
                }
            }
        }

        BlockNode::ThematicBreak { .. } => {
            output.push_str("---\n");
        }

        BlockNode::Table { header, rows, .. } => {
            // Header
            output.push('|');
            for cell in header {
                output.push(' ');
                inline_to_markdown(output, &cell.content)?;
                output.push(' ');
                output.push('|');
            }
            output.push('\n');

            // Separator
            output.push('|');
            for _ in header {
                output.push_str(" --- |");
            }
            output.push('\n');

            // Rows
            for row in rows {
                output.push('|');
                for cell in row {
                    output.push(' ');
                    inline_to_markdown(output, &cell.content)?;
                    output.push(' ');
                    output.push('|');
                }
                output.push('\n');
            }
        }

        BlockNode::RawHtml { content, .. } => {
            output.push_str(content);
            output.push('\n');
        }

        BlockNode::MathBlock { content, .. } => {
            output.push_str("$$\n");
            output.push_str(content);
            if !content.ends_with('\n') {
                output.push('\n');
            }
            output.push_str("$$\n");
        }
    }

    Ok(())
}

/// Convert inline nodes to Markdown
fn inline_to_markdown(
    output: &mut String,
    nodes: &[crate::parser::ast::InlineNode],
) -> Result<()> {
    use crate::parser::ast::InlineNode;

    for node in nodes {
        match node {
            InlineNode::Text { content, .. } => {
                output.push_str(content);
            }

            InlineNode::Emphasis { content, .. } => {
                output.push('*');
                inline_to_markdown(output, content)?;
                output.push('*');
            }

            InlineNode::Strong { content, .. } => {
                output.push_str("**");
                inline_to_markdown(output, content)?;
                output.push_str("**");
            }

            InlineNode::Strikethrough { content, .. } => {
                output.push_str("~~");
                inline_to_markdown(output, content)?;
                output.push_str("~~");
            }

            InlineNode::Code { content, .. } => {
                output.push('`');
                output.push_str(content);
                output.push('`');
            }

            InlineNode::LineBreak { .. } => {
                output.push('\n');
            }

            InlineNode::Link { text, url, title, .. } => {
                output.push('[');
                inline_to_markdown(output, text)?;
                output.push_str("](");
                output.push_str(url);
                if let Some(t) = title {
                    output.push_str(" \"");
                    output.push_str(t);
                    output.push('"');
                }
                output.push(')');
            }

            InlineNode::Image { alt, url, title, .. } => {
                output.push_str("![");
                output.push_str(alt);
                output.push_str("](");
                output.push_str(url);
                if let Some(t) = title {
                    output.push_str(" \"");
                    output.push_str(t);
                    output.push('"');
                }
                output.push(')');
            }

            InlineNode::RawHtml { content, .. } => {
                output.push_str(content);
            }

            InlineNode::MathInline { content, .. } => {
                output.push('$');
                output.push_str(content);
                output.push('$');
            }

            InlineNode::Highlight { content, .. } => {
                output.push_str("==");
                inline_to_markdown(output, content)?;
                output.push_str("==");
            }

            InlineNode::Subscript { content, .. } => {
                output.push('~');
                inline_to_markdown(output, content)?;
                output.push('~');
            }

            InlineNode::Superscript { content, .. } => {
                output.push('^');
                inline_to_markdown(output, content)?;
                output.push('^');
            }
        }
    }

    Ok(())
}

/// Convert block to plain text
fn block_to_text(output: &mut String, block: &crate::parser::ast::BlockNode) {
    use crate::parser::ast::BlockNode;
    use crate::parser::ast::InlineNode;

    match block {
        BlockNode::Paragraph { content, .. }
        | BlockNode::Heading { content, .. } => {
            inline_to_text(output, content);
        }

        BlockNode::BlockQuote { children, .. } => {
            for child in children {
                output.push_str("> ");
                block_to_text(output, child);
                output.push('\n');
            }
        }

        BlockNode::CodeBlock { content, .. } => {
            output.push_str(content);
        }

        BlockNode::OrderedList { items, .. } => {
            for (i, item) in items.iter().enumerate() {
                output.push_str(&format!("{}. ", i + 1));
                if let Some(first) = item.children.first() {
                    block_to_text(output, first);
                }
                output.push('\n');
            }
        }

        BlockNode::UnorderedList { items, .. } => {
            for item in items {
                output.push_str("- ");
                if let Some(first) = item.children.first() {
                    block_to_text(output, first);
                }
                output.push('\n');
            }
        }

        _ => {}
    }
}

/// Convert inline nodes to plain text
fn inline_to_text(output: &mut String, nodes: &[crate::parser::ast::InlineNode]) {
    use crate::parser::ast::InlineNode;

    for node in nodes {
        match node {
            InlineNode::Text { content, .. } => output.push_str(content),
            InlineNode::Code { content, .. } => output.push_str(content),
            InlineNode::Emphasis { content, .. }
            | InlineNode::Strong { content, .. }
            | InlineNode::Strikethrough { content, .. } => {
                inline_to_text(output, content);
            }
            InlineNode::Link { text, .. } => inline_to_text(output, text),
            InlineNode::Image { alt, .. } => output.push_str(alt),
            InlineNode::LineBreak { .. } => output.push(' '),
            _ => {}
        }
    }
}

/// Default CSS for HTML export
const DEFAULT_EXPORT_CSS: &str = r#"
body {
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, "Helvetica Neue", Arial, sans-serif;
    font-size: 16px;
    line-height: 1.6;
    color: #333;
    max-width: 900px;
    margin: 0 auto;
    padding: 20px;
}
h1, h2, h3, h4, h5, h6 { font-weight: 600; line-height: 1.25; }
h1 { font-size: 2em; border-bottom: 1px solid #eaecef; padding-bottom: 0.3em; }
h2 { font-size: 1.5em; border-bottom: 1px solid #eaecef; padding-bottom: 0.3em; }
pre { background-color: #f6f8fa; border-radius: 6px; padding: 16px; overflow: auto; }
code { background-color: rgba(27,31,35,0.05); padding: 0.2em 0.4em; border-radius: 3px; }
blockquote { border-left: 0.25em solid #dfe2e5; color: #6a737d; padding-left: 1em; margin-left: 0; }
table { border-collapse: collapse; width: 100%; }
th, td { border: 1px solid #dfe2e5; padding: 6px 13px; }
tr:nth-child(2n) { background-color: #f6f8fa; }
"#;

/// Export document to file
pub async fn export_to_file(
    document: &Document,
    path: &Path,
    config: &ExportConfig,
) -> Result<()> {
    let content = export_to_string(document, config)?;
    tokio::fs::write(path, content)
        .await
        .with_context(|| format!("Failed to write export file: {}", path.display()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse_markdown;

    #[test]
    fn test_export_html() {
        let doc = parse_markdown("# Hello\n\nWorld").unwrap();
        let config = ExportConfig::new(ExportFormat::Html);
        let html = export_to_string(&doc, &config).unwrap();
        assert!(html.contains("<h1 id=\"hello\">Hello</h1>"));
        assert!(html.contains("<p>World</p>"));
    }

    #[test]
    fn test_export_markdown() {
        let doc = parse_markdown("# Hello\n\nWorld").unwrap();
        let config = ExportConfig::new(ExportFormat::Markdown);
        let md = export_to_string(&doc, &config).unwrap();
        assert!(md.contains("# Hello"));
        assert!(md.contains("World"));
    }

    #[test]
    fn test_export_json() {
        let doc = parse_markdown("# Hello").unwrap();
        let config = ExportConfig::new(ExportFormat::Json);
        let json = export_to_string(&doc, &config).unwrap();
        // Check for document structure (UUID keys and Heading content)
        assert!(json.contains("children"));
        assert!(json.contains("Hello"));
    }
}
