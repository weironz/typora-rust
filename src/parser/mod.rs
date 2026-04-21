//! Markdown parser module
//!
//! Converts Markdown text into an Abstract Syntax Tree (AST).
//! Uses pulldown-cmark as the underlying parser.

pub mod ast;

use crate::parser::ast::*;
use anyhow::{Context, Result};
use pulldown_cmark::{BlockQuoteKind, Event, Options, Parser, Tag, TagEnd};

/// Markdown parser configuration
#[derive(Debug, Clone)]
pub struct ParserConfig {
    /// Enable GitHub Flavored Markdown (GFM) extensions
    pub gfm: bool,
    /// Enable strikethrough
    pub strikethrough: bool,
    /// Enable tables
    pub tables: bool,
    /// Enable footnotes
    pub footnotes: bool,
    /// Enable task lists
    pub tasklists: bool,
    /// Enable smart punctuation
    pub smart_punctuation: bool,
    /// Enable heading attributes
    pub heading_attributes: bool,
}

impl Default for ParserConfig {
    fn default() -> Self {
        Self {
            gfm: true,
            strikethrough: true,
            tables: true,
            footnotes: true,
            tasklists: true,
            smart_punctuation: true,
            heading_attributes: true,
        }
    }
}

impl ParserConfig {
    /// Convert config to pulldown-cmark Options
    fn to_options(&self) -> Options {
        let mut options = Options::empty();

        if self.gfm || self.strikethrough {
            options.insert(Options::ENABLE_STRIKETHROUGH);
        }
        if self.gfm || self.tables {
            options.insert(Options::ENABLE_TABLES);
        }
        if self.footnotes {
            options.insert(Options::ENABLE_FOOTNOTES);
        }
        if self.gfm || self.tasklists {
            options.insert(Options::ENABLE_TASKLISTS);
        }
        if self.smart_punctuation {
            options.insert(Options::ENABLE_SMART_PUNCTUATION);
        }
        if self.heading_attributes {
            options.insert(Options::ENABLE_HEADING_ATTRIBUTES);
        }

        options.insert(Options::ENABLE_DEFINITION_LIST);
        options.insert(Options::ENABLE_SUPERSCRIPT);
        options.insert(Options::ENABLE_SUBSCRIPT);
        options.insert(Options::ENABLE_MATH);
        options.insert(Options::ENABLE_WIKILINKS);
        options.insert(Options::ENABLE_GFM);

        options
    }
}

/// Markdown to AST parser
pub struct MarkdownParser {
    config: ParserConfig,
}

impl MarkdownParser {
    /// Create a new parser with default configuration
    pub fn new() -> Self {
        Self {
            config: ParserConfig::default(),
        }
    }

    /// Create a parser with custom configuration
    pub fn with_config(config: ParserConfig) -> Self {
        Self { config }
    }

    /// Parse Markdown text into a Document AST
    pub fn parse(&self, input: &str) -> Result<Document> {
        let options = self.config.to_options();
        let parser = Parser::new_ext(input, options);

        let mut document = Document::new();
        let events: Vec<Event> = parser.collect();

        let blocks = self.events_to_blocks(&events)?;
        document.children = blocks;

        // Extract title from first heading if present
        if let Some(first_block) = document.children.first() {
            if let BlockNode::Heading { level: 1, content, .. } = first_block {
                if content.len() == 1 {
                    if let InlineNode::Text { content: text, .. } = &content[0] {
                        document.title = Some(text.clone());
                    }
                }
            }
        }

        Ok(document)
    }

    /// Convert pulldown-cmark events to BlockNodes
    fn events_to_blocks(&self, events: &[Event]) -> Result<Vec<BlockNode>> {
        let mut blocks = Vec::new();
        let mut i = 0;

        while i < events.len() {
            let (block, consumed) = self.parse_block(events, i)?;
            if let Some(b) = block {
                blocks.push(b);
            }
            i += consumed;
        }

        Ok(blocks)
    }

    /// Parse a single block starting at position i
    fn parse_block(&self, events: &[Event], start: usize) -> Result<(Option<BlockNode>, usize)> {
        if start >= events.len() {
            return Ok((None, 0));
        }

        match &events[start] {
            Event::Start(Tag::Paragraph) => {
                let (content, end_pos) = self.collect_until_end(events, start, TagEnd::Paragraph)?;
                let inline = self.events_to_inline(&content)?;
                Ok((
                    Some(BlockNode::Paragraph {
                        id: NodeId::new(),
                        content: inline,
                    }),
                    end_pos - start + 1,
                ))
            }

            Event::Start(Tag::Heading { level, .. }) => {
                let tag_end = TagEnd::Heading(*level);
                let level_num = match level {
                    pulldown_cmark::HeadingLevel::H1 => 1,
                    pulldown_cmark::HeadingLevel::H2 => 2,
                    pulldown_cmark::HeadingLevel::H3 => 3,
                    pulldown_cmark::HeadingLevel::H4 => 4,
                    pulldown_cmark::HeadingLevel::H5 => 5,
                    pulldown_cmark::HeadingLevel::H6 => 6,
                };
                let (content, end_pos) = self.collect_until_end(events, start, tag_end)?;
                let inline = self.events_to_inline(&content)?;
                Ok((
                    Some(BlockNode::Heading {
                        id: NodeId::new(),
                        level: level_num,
                        content: inline,
                    }),
                    end_pos - start + 1,
                ))
            }

            Event::Start(Tag::BlockQuote(_)) => {
                let (content, end_pos) = self.collect_until_end(events, start, TagEnd::BlockQuote(None))?;
                let inner_blocks = self.events_to_blocks(&content)?;
                Ok((
                    Some(BlockNode::BlockQuote {
                        id: NodeId::new(),
                        children: inner_blocks,
                    }),
                    end_pos - start + 1,
                ))
            }

            Event::Start(Tag::CodeBlock(kind)) => {
                let (content, end_pos) = self.collect_until_end(events, start, TagEnd::CodeBlock)?;
                let (lang, meta, text) = self.extract_code_block_info(kind, &content)?;
                Ok((
                    Some(BlockNode::CodeBlock {
                        id: NodeId::new(),
                        language: lang,
                        content: text,
                        meta,
                    }),
                    end_pos - start + 1,
                ))
            }

            Event::Start(Tag::List(start_num)) => {
                let is_ordered = start_num.is_some();
                let (items, end_pos) = self.parse_list(events, start, is_ordered)?;

                if is_ordered {
                    Ok((
                        Some(BlockNode::OrderedList {
                            id: NodeId::new(),
                            start_number: start_num.unwrap_or(1) as u32,
                            items,
                        }),
                        end_pos - start + 1,
                    ))
                } else {
                    Ok((
                        Some(BlockNode::UnorderedList {
                            id: NodeId::new(),
                            items,
                        }),
                        end_pos - start + 1,
                    ))
                }
            }

            Event::Start(Tag::Item) => {
                // Standalone list item (shouldn't happen in well-formed Markdown)
                let (content, end_pos) = self.collect_until_end(events, start, TagEnd::Item)?;
                let inner_blocks = self.events_to_blocks(&content)?;
                Ok((
                    Some(BlockNode::Paragraph {
                        id: NodeId::new(),
                        content: vec![InlineNode::text("Invalid list item")],
                    }),
                    end_pos - start + 1,
                ))
            }

            Event::Rule => Ok((Some(BlockNode::ThematicBreak { id: NodeId::new() }), 1)),

            Event::Start(Tag::Table(alignments)) => {
                let (table, end_pos) = self.parse_table(events, start, alignments.to_vec())?;
                Ok((Some(table), end_pos - start + 1))
            }

            Event::Html(html) => Ok((
                Some(BlockNode::RawHtml {
                    id: NodeId::new(),
                    content: html.to_string(),
                }),
                1,
            )),

            // Task list handling is done through regular list parsing
            Event::Start(Tag::BlockQuote(_)) => {
                let (content, end_pos) = self.collect_until_end(events, start, TagEnd::BlockQuote(None))?;
                let inner_blocks = self.events_to_blocks(&content)?;
                Ok((
                    Some(BlockNode::BlockQuote {
                        id: NodeId::new(),
                        children: inner_blocks,
                    }),
                    end_pos - start + 1,
                ))
            }

            // Skip events we don't handle
            Event::End(_) => Ok((None, 1)),
            Event::Text(_) | Event::Code(_) => {
                // Loose text becomes a paragraph
                let (content, end_pos) = self.collect_text_events(events, start)?;
                Ok((
                    Some(BlockNode::Paragraph {
                        id: NodeId::new(),
                        content,
                    }),
                    end_pos - start,
                ))
            }

            _ => Ok((None, 1)),
        }
    }

    /// Collect event indices until matching end tag
    fn collect_until_end<'a>(
        &self,
        events: &[Event<'a>],
        start: usize,
        end_tag: TagEnd,
    ) -> Result<(Vec<Event<'a>>, usize)> {
        let mut content = Vec::new();
        let mut depth = 1;
        let mut i = start + 1;

        while i < events.len() && depth > 0 {
            match &events[i] {
                Event::Start(_) => depth += 1,
                Event::End(tag_end) => {
                    if *tag_end == end_tag && depth == 1 {
                        return Ok((content, i));
                    }
                    depth -= 1;
                }
                _ => {}
            }
            content.push(events[i].clone());
            i += 1;
        }

        Ok((content, events.len().saturating_sub(1)))
    }

    /// Extract code block information
    fn extract_code_block_info(
        &self,
        kind: &pulldown_cmark::CodeBlockKind,
        events: &[Event],
    ) -> Result<(Option<String>, Option<String>, String)> {
        let lang = match kind {
            pulldown_cmark::CodeBlockKind::Fenced(info) => {
                let info_str = info.to_string();
                let parts: Vec<&str> = info_str.split_whitespace().collect();
                if parts.is_empty() {
                    (None, None)
                } else if parts.len() == 1 {
                    (Some(parts[0].to_string()), None)
                } else {
                    (
                        Some(parts[0].to_string()),
                        Some(parts[1..].join(" ")),
                    )
                }
            }
            pulldown_cmark::CodeBlockKind::Indented => (None, None),
        };

        let mut text = String::new();
        for event in events {
            if let Event::Text(t) = event {
                text.push_str(t);
            }
        }

        Ok((lang.0, lang.1, text))
    }

    /// Parse a list (ordered or unordered)
    fn parse_list(
        &self,
        events: &[Event],
        start: usize,
        is_ordered: bool,
    ) -> Result<(Vec<ListItem>, usize)> {
        let mut items = Vec::new();
        let mut i = start + 1;

        while i < events.len() {
            match &events[i] {
                Event::Start(Tag::Item) => {
                    let (content, end_pos) =
                        self.collect_until_end(events, i, TagEnd::Item)?;
                    let blocks = self.events_to_blocks(&content)?;
                    items.push(ListItem::new(blocks));
                    i = end_pos + 1;
                }
                Event::End(TagEnd::List(_)) => return Ok((items, i)),
                _ => i += 1,
            }
        }

        Ok((items, events.len().saturating_sub(1)))
    }

    /// Parse task list
    fn parse_task_list(
        &self,
        events: &[Event],
        start: usize,
    ) -> Result<(Vec<TaskItem>, usize)> {
        let mut items = Vec::new();
        let mut i = start + 1;

        while i < events.len() {
            match &events[i] {
                Event::Start(Tag::Item) => {
                    let (content, end_pos) =
                        self.collect_until_end(events, i, TagEnd::Item)?;
                    let (checked, blocks) = self.extract_task_item(&content)?;
                    items.push(TaskItem::new(checked, blocks));
                    i = end_pos + 1;
                }
                Event::End(TagEnd::List(_)) => return Ok((items, i)),
                _ => i += 1,
            }
        }

        Ok((items, events.len().saturating_sub(1)))
    }

    /// Extract task item checkbox state and content
    fn extract_task_item(&self, events: &[Event]) -> Result<(bool, Vec<BlockNode>)> {
        // Check if first text starts with [ ] or [x]
        let checked = events.iter().any(|e| {
            if let Event::Text(t) = e {
                let s = t.trim_start();
                s.starts_with("[x]") || s.starts_with("[X]")
            } else {
                false
            }
        });

        // Remove checkbox marker from content
        let filtered_events: Vec<Event> = events
            .iter()
            .filter(|e| {
                if let Event::Text(t) = e {
                    let s = t.trim_start();
                    !s.starts_with("[ ]") && !s.starts_with("[x]") && !s.starts_with("[X]")
                } else {
                    true
                }
            })
            .cloned()
            .collect();

        let blocks = self.events_to_blocks(&filtered_events)?;
        Ok((checked, blocks))
    }

    /// Check if this is a task list
    fn is_task_list(&self, events: &[Event], start: usize) -> bool {
        events.iter().skip(start).take(10).any(|e| {
            if let Event::Text(t) = e {
                let s = t.trim_start();
                s.starts_with("[ ]") || s.starts_with("[x]") || s.starts_with("[X]")
            } else {
                false
            }
        })
    }

    /// Parse table
    fn parse_table(
        &self,
        events: &[Event],
        start: usize,
        alignments: Vec<pulldown_cmark::Alignment>,
    ) -> Result<(BlockNode, usize)> {
        let (content, end_pos) = self.collect_until_end(events, start, TagEnd::Table)?;

        let mut header = Vec::new();
        let mut rows = Vec::new();
        let mut current_row = Vec::new();
        let mut in_header = false;

        let mut i = 0;
        while i < content.len() {
            match &content[i] {
                Event::Start(Tag::TableHead) => {
                    in_header = true;
                    i += 1;
                }
                Event::End(TagEnd::TableHead) => {
                    in_header = false;
                    i += 1;
                }
                Event::Start(Tag::TableRow) => {
                    current_row = Vec::new();
                    i += 1;
                }
                Event::End(TagEnd::TableRow) => {
                    if in_header {
                        header = current_row.clone();
                    } else {
                        rows.push(current_row.clone());
                    }
                    i += 1;
                }
                Event::Start(Tag::TableCell) => {
                    let (cell_content, end) =
                        self.collect_until_end(&content, i, TagEnd::TableCell)?;
                    let inline = self.events_to_inline(&cell_content)?;
                    current_row.push(TableCell::new(inline));
                    i = end + 1;
                }
                _ => i += 1,
            }
        }

        let alignments = alignments
            .into_iter()
            .map(|a| match a {
                pulldown_cmark::Alignment::Left => ColumnAlignment::Left,
                pulldown_cmark::Alignment::Center => ColumnAlignment::Center,
                pulldown_cmark::Alignment::Right => ColumnAlignment::Right,
                pulldown_cmark::Alignment::None => ColumnAlignment::None,
            })
            .collect();

        Ok((
            BlockNode::Table {
                id: NodeId::new(),
                header,
                rows,
                alignments,
            },
            end_pos,
        ))
    }

    /// Convert events to inline nodes
    fn events_to_inline(&self, events: &[Event]) -> Result<Vec<InlineNode>> {
        let mut nodes = Vec::new();
        let mut i = 0;

        while i < events.len() {
            let (node, consumed) = self.parse_inline(events, i)?;
            if let Some(n) = node {
                nodes.push(n);
            }
            i += consumed;
        }

        Ok(nodes)
    }

    /// Parse a single inline element
    fn parse_inline(
        &self,
        events: &[Event],
        start: usize,
    ) -> Result<(Option<InlineNode>, usize)> {
        if start >= events.len() {
            return Ok((None, 0));
        }

        match &events[start] {
            Event::Text(text) => Ok((
                Some(InlineNode::Text {
                    id: NodeId::new(),
                    content: text.to_string(),
                }),
                1,
            )),

            Event::Code(code) => Ok((
                Some(InlineNode::Code {
                    id: NodeId::new(),
                    content: code.to_string(),
                }),
                1,
            )),

            Event::Start(Tag::Emphasis) => {
                let (content, end_pos) = self.collect_until_end(events, start, TagEnd::Emphasis)?;
                let inner = self.events_to_inline(&content)?;
                Ok((
                    Some(InlineNode::Emphasis {
                        id: NodeId::new(),
                        content: inner,
                    }),
                    end_pos - start + 1,
                ))
            }

            Event::Start(Tag::Strong) => {
                let (content, end_pos) = self.collect_until_end(events, start, TagEnd::Strong)?;
                let inner = self.events_to_inline(&content)?;
                Ok((
                    Some(InlineNode::Strong {
                        id: NodeId::new(),
                        content: inner,
                    }),
                    end_pos - start + 1,
                ))
            }

            Event::Start(Tag::Strikethrough) => {
                let (content, end_pos) =
                    self.collect_until_end(events, start, TagEnd::Strikethrough)?;
                let inner = self.events_to_inline(&content)?;
                Ok((
                    Some(InlineNode::Strikethrough {
                        id: NodeId::new(),
                        content: inner,
                    }),
                    end_pos - start + 1,
                ))
            }

            Event::Start(Tag::Link { dest_url, title, .. }) => {
                let (content, end_pos) = self.collect_until_end(events, start, TagEnd::Link)?;
                let text = self.events_to_inline(&content)?;
                Ok((
                    Some(InlineNode::Link {
                        id: NodeId::new(),
                        text,
                        url: dest_url.to_string(),
                        title: if title.is_empty() {
                            None
                        } else {
                            Some(title.to_string())
                        },
                    }),
                    end_pos - start + 1,
                ))
            }

            Event::Start(Tag::Image { dest_url, title, .. }) => {
                // Images are leaf nodes, no content to parse
                // But we need to skip past the image alt text
                let (content, end_pos) = self.collect_until_end(events, start, TagEnd::Image)?;
                let alt_text: String = content
                    .iter()
                    .filter_map(|e| {
                        if let Event::Text(t) = e {
                            Some(t.as_ref())
                        } else {
                            None
                        }
                    })
                    .collect();
                Ok((
                    Some(InlineNode::Image {
                        id: NodeId::new(),
                        alt: alt_text,
                        url: dest_url.to_string(),
                        title: if title.is_empty() {
                            None
                        } else {
                            Some(title.to_string())
                        },
                    }),
                    end_pos - start + 1,
                ))
            }

            Event::SoftBreak | Event::HardBreak => Ok((Some(InlineNode::LineBreak { id: NodeId::new() }), 1)),

            Event::Html(html) => Ok((
                Some(InlineNode::RawHtml {
                    id: NodeId::new(),
                    content: html.to_string(),
                }),
                1,
            )),

            Event::InlineMath(math) => Ok((
                Some(InlineNode::MathInline {
                    id: NodeId::new(),
                    content: math.to_string(),
                }),
                1,
            )),

            Event::DisplayMath(math) => {
                // Display math in inline context is treated as text
                Ok((
                    Some(InlineNode::Text {
                        id: NodeId::new(),
                        content: format!("$${}$$", math),
                    }),
                    1,
                ))
            }

            Event::Start(Tag::Superscript) => {
                let (content, end_pos) =
                    self.collect_until_end(events, start, TagEnd::Superscript)?;
                let inner = self.events_to_inline(&content)?;
                Ok((
                    Some(InlineNode::Superscript {
                        id: NodeId::new(),
                        content: inner,
                    }),
                    end_pos - start + 1,
                ))
            }

            Event::Start(Tag::Subscript) => {
                let (content, end_pos) =
                    self.collect_until_end(events, start, TagEnd::Subscript)?;
                let inner = self.events_to_inline(&content)?;
                Ok((
                    Some(InlineNode::Subscript {
                        id: NodeId::new(),
                        content: inner,
                    }),
                    end_pos - start + 1,
                ))
            }

            Event::End(_) => Ok((None, 1)),

            _ => Ok((None, 1)),
        }
    }

    /// Collect consecutive text events into a single paragraph
    fn collect_text_events(&self, events: &[Event], start: usize) -> Result<(Vec<InlineNode>, usize)> {
        let mut content = String::new();
        let mut i = start;

        while i < events.len() {
            match &events[i] {
                Event::Text(t) => content.push_str(t),
                Event::Code(c) => {
                    return Ok((
                        vec![InlineNode::Code {
                            id: NodeId::new(),
                            content: c.to_string(),
                        }],
                        i - start + 1,
                    ))
                }
                Event::Start(_) | Event::End(_) => break,
                _ => {}
            }
            i += 1;
        }

        if content.is_empty() {
            Ok((Vec::new(), 1))
        } else {
            Ok((
                vec![InlineNode::Text {
                    id: NodeId::new(),
                    content,
                }],
                i - start,
            ))
        }
    }
}

impl Default for MarkdownParser {
    fn default() -> Self {
        Self::new()
    }
}

/// Convenience function to parse Markdown text
pub fn parse_markdown(input: &str) -> Result<Document> {
    let parser = MarkdownParser::new();
    parser.parse(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_paragraph() {
        let parser = MarkdownParser::new();
        let doc = parser.parse("Hello, world!").unwrap();
        assert_eq!(doc.children.len(), 1);
        assert!(matches!(&doc.children[0], BlockNode::Paragraph { .. }));
    }

    #[test]
    fn test_parse_heading() {
        let parser = MarkdownParser::new();
        let doc = parser.parse("# Title\n\n## Subtitle").unwrap();
        assert_eq!(doc.children.len(), 2);
        assert!(matches!(&doc.children[0], BlockNode::Heading { level: 1, .. }));
        assert!(matches!(&doc.children[1], BlockNode::Heading { level: 2, .. }));
    }

    #[test]
    fn test_parse_emphasis() {
        let parser = MarkdownParser::new();
        let doc = parser.parse("*italic* and **bold**").unwrap();
        assert_eq!(doc.children.len(), 1);
    }

    #[test]
    fn test_parse_list() {
        let parser = MarkdownParser::new();
        let doc = parser.parse("- Item 1\n- Item 2\n- Item 3").unwrap();
        assert_eq!(doc.children.len(), 1);
        assert!(matches!(&doc.children[0], BlockNode::UnorderedList { .. }));
    }

    #[test]
    fn test_parse_code_block() {
        let parser = MarkdownParser::new();
        let doc = parser.parse("```rust\nfn main() {}\n```").unwrap();
        assert_eq!(doc.children.len(), 1);
        if let BlockNode::CodeBlock { language, content, .. } = &doc.children[0] {
            assert_eq!(language.as_ref().unwrap(), "rust");
            assert_eq!(content.trim(), "fn main() {}");
        } else {
            panic!("Expected CodeBlock");
        }
    }
}
