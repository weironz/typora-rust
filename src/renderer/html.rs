//! HTML renderer for Markdown AST
//!
//! Converts the document AST to HTML output.

use crate::parser::ast::*;
use std::fmt::Write;

/// HTML rendering configuration
#[derive(Debug, Clone)]
pub struct RenderConfig {
    /// Whether to render hard line breaks as <br>
    pub hard_breaks: bool,
    /// Whether to add id attributes to headings
    pub heading_ids: bool,
    /// Whether to add CSS classes
    pub add_classes: bool,
    /// Whether to escape HTML in code blocks
    pub escape_code: bool,
    /// Whether to render math with MathJax/KaTeX delimiters
    pub math_support: bool,
}

impl Default for RenderConfig {
    fn default() -> Self {
        Self {
            hard_breaks: true,
            heading_ids: true,
            add_classes: true,
            escape_code: true,
            math_support: true,
        }
    }
}

/// HTML renderer
pub struct HtmlRenderer {
    config: RenderConfig,
}

impl HtmlRenderer {
    /// Create a new HTML renderer with default configuration
    pub fn new() -> Self {
        Self {
            config: RenderConfig::default(),
        }
    }

    /// Create a renderer with custom configuration
    pub fn with_config(config: RenderConfig) -> Self {
        Self { config }
    }

    /// Render a document to HTML
    pub fn render(&self, document: &Document) -> String {
        let mut output = String::new();

        // Render document children
        for block in &document.children {
            self.render_block(&mut output, block);
            output.push('\n');
        }

        output
    }

    /// Render a single block element
    fn render_block(&self, output: &mut String, block: &BlockNode) {
        match block {
            BlockNode::Paragraph { content, .. } => {
                output.push_str("<p>");
                self.render_inline_nodes(output, content);
                output.push_str("</p>");
            }

            BlockNode::Heading { level, content, .. } => {
                let tag = match level {
                    1 => "h1",
                    2 => "h2",
                    3 => "h3",
                    4 => "h4",
                    5 => "h5",
                    _ => "h6",
                };

                if self.config.heading_ids && !content.is_empty() {
                    let id = self.generate_heading_id(content);
                    write!(output, "<{} id=\"{}\">", tag, id).unwrap();
                } else {
                    write!(output, "<{}>", tag).unwrap();
                }
                self.render_inline_nodes(output, content);
                write!(output, "</{}>", tag).unwrap();
            }

            BlockNode::BlockQuote { children, .. } => {
                output.push_str("<blockquote>\n");
                for child in children {
                    self.render_block(output, child);
                    output.push('\n');
                }
                output.push_str("</blockquote>");
            }

            BlockNode::CodeBlock { language, content, meta, .. } => {
                output.push_str("<pre>");

                if let Some(lang) = language {
                    write!(output, "<code class=\"language-{lang}\">").unwrap();
                } else {
                    output.push_str("<code>");
                }

                if self.config.escape_code {
                    self.write_escaped(output, content);
                } else {
                    output.push_str(content);
                }

                output.push_str("</code></pre>");
            }

            BlockNode::OrderedList { start_number, items, .. } => {
                if *start_number != 1 {
                    write!(output, "<ol start=\"{}\">\n", start_number).unwrap();
                } else {
                    output.push_str("<ol>\n");
                }

                for item in items {
                    self.render_list_item(output, item);
                }

                output.push_str("</ol>");
            }

            BlockNode::UnorderedList { items, .. } => {
                output.push_str("<ul>\n");
                for item in items {
                    self.render_list_item(output, item);
                }
                output.push_str("</ul>");
            }

            BlockNode::TaskList { items, .. } => {
                output.push_str("<ul class=\"task-list\">\n");
                for item in items {
                    self.render_task_item(output, item);
                }
                output.push_str("</ul>");
            }

            BlockNode::ThematicBreak { .. } => {
                output.push_str("<hr />");
            }

            BlockNode::Table { header, rows, alignments, .. } => {
                output.push_str("<table>\n<thead>\n<tr>\n");

                // Render header
                for (i, cell) in header.iter().enumerate() {
                    let align = alignments.get(i).copied().unwrap_or_default();
                    self.render_table_cell(output, cell, "th", align);
                }

                output.push_str("</tr>\n</thead>\n<tbody>\n");

                // Render rows
                for row in rows {
                    output.push_str("<tr>\n");
                    for (i, cell) in row.iter().enumerate() {
                        let align = alignments.get(i).copied().unwrap_or_default();
                        self.render_table_cell(output, cell, "td", align);
                    }
                    output.push_str("</tr>\n");
                }

                output.push_str("</tbody>\n</table>");
            }

            BlockNode::RawHtml { content, .. } => {
                output.push_str(content);
            }

            BlockNode::MathBlock { content, .. } => {
                if self.config.math_support {
                    // Use display math delimiters for MathJax/KaTeX
                    write!(output, "$$\n{}\n$$", content.trim()).unwrap();
                } else {
                    output.push_str("<pre><code>");
                    self.write_escaped(output, content);
                    output.push_str("</code></pre>");
                }
            }
        }
    }

    /// Render list item
    fn render_list_item(&self, output: &mut String, item: &ListItem) {
        output.push_str("<li>");

        // If item has a single paragraph, render inline (no <p> tags)
        if item.children.len() == 1 {
            if let BlockNode::Paragraph { content, .. } = &item.children[0] {
                self.render_inline_nodes(output, content);
            } else {
                self.render_block(output, &item.children[0]);
            }
        } else {
            for child in &item.children {
                self.render_block(output, child);
            }
        }

        output.push_str("</li>\n");
    }

    /// Render task list item
    fn render_task_item(&self, output: &mut String, item: &TaskItem) {
        let checked = if item.checked { " checked=\"\"" } else { "" };
        write!(
            output,
            "<li class=\"task-list-item\"><input type=\"checkbox\" disabled=\"\"{} /> ",
            checked
        )
        .unwrap();

        // Render content
        if item.content.len() == 1 {
            if let BlockNode::Paragraph { content, .. } = &item.content[0] {
                self.render_inline_nodes(output, content);
            } else {
                self.render_block(output, &item.content[0]);
            }
        } else {
            for child in &item.content {
                self.render_block(output, child);
            }
        }

        output.push_str("</li>\n");
    }

    /// Render table cell
    fn render_table_cell(
        &self,
        output: &mut String,
        cell: &TableCell,
        tag: &str,
        align: ColumnAlignment,
    ) {
        match align {
            ColumnAlignment::Left => {
                write!(output, "<{} style=\"text-align: left\">", tag).unwrap();
            }
            ColumnAlignment::Center => {
                write!(output, "<{} style=\"text-align: center\">", tag).unwrap();
            }
            ColumnAlignment::Right => {
                write!(output, "<{} style=\"text-align: right\">", tag).unwrap();
            }
            ColumnAlignment::None => {
                write!(output, "<{}>", tag).unwrap();
            }
        }

        self.render_inline_nodes(output, &cell.content);
        write!(output, "</{}>\n", tag).unwrap();
    }

    /// Render inline nodes
    fn render_inline_nodes(&self, output: &mut String, nodes: &[InlineNode]) {
        for node in nodes {
            self.render_inline(output, node);
        }
    }

    /// Render a single inline element
    fn render_inline(&self, output: &mut String, node: &InlineNode) {
        match node {
            InlineNode::Text { content, .. } => {
                self.write_escaped(output, content);
            }

            InlineNode::Emphasis { content, .. } => {
                output.push_str("<em>");
                self.render_inline_nodes(output, content);
                output.push_str("</em>");
            }

            InlineNode::Strong { content, .. } => {
                output.push_str("<strong>");
                self.render_inline_nodes(output, content);
                output.push_str("</strong>");
            }

            InlineNode::Strikethrough { content, .. } => {
                output.push_str("<del>");
                self.render_inline_nodes(output, content);
                output.push_str("</del>");
            }

            InlineNode::Code { content, .. } => {
                output.push_str("<code>");
                self.write_escaped(output, content);
                output.push_str("</code>");
            }

            InlineNode::LineBreak { .. } => {
                if self.config.hard_breaks {
                    output.push_str("<br />");
                } else {
                    output.push('\n');
                }
            }

            InlineNode::Link { text, url, title, .. } => {
                if let Some(title) = title {
                    write!(
                        output,
                        "<a href=\"{}\" title=\"{}\">",
                        self.escape_attribute(url),
                        self.escape_attribute(title)
                    )
                    .unwrap();
                } else {
                    write!(output, "<a href=\"{}\">", self.escape_attribute(url)).unwrap();
                }
                self.render_inline_nodes(output, text);
                output.push_str("</a>");
            }

            InlineNode::Image { alt, url, title, .. } => {
                if let Some(title) = title {
                    write!(
                        output,
                        "<img src=\"{}\" alt=\"{}\" title=\"{}\" />",
                        self.escape_attribute(url),
                        self.escape_attribute(alt),
                        self.escape_attribute(title)
                    )
                    .unwrap();
                } else {
                    write!(
                        output,
                        "<img src=\"{}\" alt=\"{}\" />",
                        self.escape_attribute(url),
                        self.escape_attribute(alt)
                    )
                    .unwrap();
                }
            }

            InlineNode::RawHtml { content, .. } => {
                output.push_str(content);
            }

            InlineNode::MathInline { content, .. } => {
                if self.config.math_support {
                    // Use inline math delimiters
                    write!(output, "${}$", content.trim()).unwrap();
                } else {
                    output.push_str("<code>");
                    self.write_escaped(output, content);
                    output.push_str("</code>");
                }
            }

            InlineNode::Highlight { content, .. } => {
                output.push_str("<mark>");
                self.render_inline_nodes(output, content);
                output.push_str("</mark>");
            }

            InlineNode::Subscript { content, .. } => {
                output.push_str("<sub>");
                self.render_inline_nodes(output, content);
                output.push_str("</sub>");
            }

            InlineNode::Superscript { content, .. } => {
                output.push_str("<sup>");
                self.render_inline_nodes(output, content);
                output.push_str("</sup>");
            }
        }
    }

    /// Generate a heading ID from content
    fn generate_heading_id(&self, content: &[InlineNode]) -> String {
        let text = self.extract_text(content);
        text.to_lowercase()
            .replace(' ', "-")
            .replace(|c: char| !c.is_alphanumeric() && c != '-', "")
    }

    /// Extract plain text from inline nodes
    fn extract_text(&self, nodes: &[InlineNode]) -> String {
        let mut text = String::new();
        for node in nodes {
            match node {
                InlineNode::Text { content, .. } => text.push_str(content),
                InlineNode::Code { content, .. } => text.push_str(content),
                InlineNode::Emphasis { content, .. }
                | InlineNode::Strong { content, .. }
                | InlineNode::Strikethrough { content, .. }
                | InlineNode::Highlight { content, .. }
                | InlineNode::Subscript { content, .. }
                | InlineNode::Superscript { content, .. } => {
                    text.push_str(&self.extract_text(content));
                }
                InlineNode::Link { text: link_text, .. } => {
                    text.push_str(&self.extract_text(link_text));
                }
                _ => {}
            }
        }
        text
    }

    /// Write escaped HTML content
    fn write_escaped(&self, output: &mut String, text: &str) {
        for ch in text.chars() {
            match ch {
                '&' => output.push_str("&amp;"),
                '<' => output.push_str("&lt;"),
                '>' => output.push_str("&gt;"),
                '"' => output.push_str("&quot;"),
                '\'' => output.push_str("&#x27;"),
                _ => output.push(ch),
            }
        }
    }

    /// Escape attribute value
    fn escape_attribute(&self, text: &str) -> String {
        text.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
    }
}

impl Default for HtmlRenderer {
    fn default() -> Self {
        Self::new()
    }
}

/// Convenience function to render document to HTML
pub fn render_to_html(document: &Document) -> String {
    let renderer = HtmlRenderer::new();
    renderer.render(document)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse_markdown;

    #[test]
    fn test_render_paragraph() {
        let doc = parse_markdown("Hello, world!").unwrap();
        let html = render_to_html(&doc);
        assert_eq!(html.trim(), "<p>Hello, world!</p>");
    }

    #[test]
    fn test_render_heading() {
        let doc = parse_markdown("# Title").unwrap();
        let html = render_to_html(&doc);
        assert!(html.contains("<h1 id=\"title\">Title</h1>"));
    }

    #[test]
    fn test_render_emphasis() {
        let doc = parse_markdown("*italic* and **bold**").unwrap();
        let html = render_to_html(&doc);
        assert!(html.contains("<em>italic</em>"));
        assert!(html.contains("<strong>bold</strong>"));
    }

    #[test]
    fn test_render_code() {
        let doc = parse_markdown("`code`").unwrap();
        let html = render_to_html(&doc);
        assert!(html.contains("<code>code</code>"));
    }

    #[test]
    fn test_render_link() {
        let doc = parse_markdown("[link](https://example.com)").unwrap();
        let html = render_to_html(&doc);
        assert!(html.contains("<a href=\"https://example.com\">link</a>"));
    }

    #[test]
    fn test_render_code_block() {
        let doc = parse_markdown("```rust\nfn main() {}\n```").unwrap();
        let html = render_to_html(&doc);
        assert!(html.contains("<pre><code class=\"language-rust\">"));
        assert!(html.contains("fn main() {}"));
    }

    #[test]
    fn test_render_list() {
        let doc = parse_markdown("- Item 1\n- Item 2").unwrap();
        let html = render_to_html(&doc);
        assert!(html.contains("<ul>"));
        assert!(html.contains("<li>Item 1</li>"));
        assert!(html.contains("<li>Item 2</li>"));
        assert!(html.contains("</ul>"));
    }

    #[test]
    fn test_escape_html() {
        let doc = parse_markdown("`<script>alert('xss')</script>`").unwrap();
        let html = render_to_html(&doc);
        // Inline code should have escaped HTML
        assert!(html.contains("&lt;script&gt;"));
    }
}
