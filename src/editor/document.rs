//! Document editor - manages document state and editing operations

use crate::parser::ast::*;
use crate::parser::parse_markdown;
use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

/// Represents the current editing state of a document
#[derive(Debug, Clone)]
pub struct EditableDocument {
    /// The document AST
    pub document: Document,
    /// File path if saved
    pub file_path: Option<PathBuf>,
    /// Whether document has unsaved changes
    pub is_modified: bool,
    /// Current cursor position
    pub cursor: CursorPosition,
    /// Selection state
    pub selection: Option<Selection>,
    /// Edit history for undo/redo
    pub history: EditHistory,
}

impl EditableDocument {
    /// Create a new empty document
    pub fn new() -> Self {
        Self {
            document: Document::new(),
            file_path: None,
            is_modified: false,
            cursor: CursorPosition::default(),
            selection: None,
            history: EditHistory::new(),
        }
    }

    /// Create document from Markdown text
    pub fn from_markdown(text: &str) -> Result<Self> {
        let document = parse_markdown(text).context("Failed to parse Markdown")?;
        Ok(Self {
            document,
            file_path: None,
            is_modified: false,
            cursor: CursorPosition::default(),
            selection: None,
            history: EditHistory::new(),
        })
    }

    /// Load document from file
    pub async fn from_file(path: &Path) -> Result<Self> {
        let content = tokio::fs::read_to_string(path).await
            .with_context(|| format!("Failed to read file: {}", path.display()))?;

        let mut doc = Self::from_markdown(&content)?;
        doc.file_path = Some(path.to_path_buf());
        Ok(doc)
    }

    /// Save document to file
    pub async fn save(&mut self) -> Result<()> {
        if let Some(path) = &self.file_path {
            let markdown = self.to_markdown();
            tokio::fs::write(path, markdown).await
                .with_context(|| format!("Failed to write file: {}", path.display()))?;
            self.is_modified = false;
            Ok(())
        } else {
            anyhow::bail!("No file path set")
        }
    }

    /// Save document to specific path
    pub async fn save_as(&mut self, path: &Path) -> Result<()> {
        self.file_path = Some(path.to_path_buf());
        self.save().await
    }

    /// Convert document to Markdown text
    pub fn to_markdown(&self) -> String {
        let mut output = String::new();

        for (i, block) in self.document.children.iter().enumerate() {
            if i > 0 {
                output.push('\n');
            }
            self.block_to_markdown(&mut output, block);
        }

        output
    }

    /// Convert a block to Markdown
    fn block_to_markdown(&self, output: &mut String, block: &BlockNode) {
        match block {
            BlockNode::Paragraph { content, .. } => {
                self.inline_to_markdown(output, content);
            }

            BlockNode::Heading { level, content, .. } => {
                for _ in 0..*level {
                    output.push('#');
                }
                output.push(' ');
                self.inline_to_markdown(output, content);
            }

            BlockNode::BlockQuote { children, .. } => {
                for child in children {
                    let mut block_text = String::new();
                    self.block_to_markdown(&mut block_text, child);
                    for line in block_text.lines() {
                        output.push_str("> ");
                        output.push_str(line);
                        output.push('\n');
                    }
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
                output.push_str("```");
            }

            BlockNode::OrderedList { start_number, items, .. } => {
                for (i, item) in items.iter().enumerate() {
                    let num = start_number + i as u32;
                    output.push_str(&format!("{}. ", num));
                    self.list_item_to_markdown(output, item, "");
                }
            }

            BlockNode::UnorderedList { items, .. } => {
                for item in items {
                    output.push_str("- ");
                    self.list_item_to_markdown(output, item, "");
                }
            }

            BlockNode::TaskList { items, .. } => {
                for item in items {
                    let check = if item.checked { "[x]" } else { "[ ]" };
                    output.push_str(&format!("- {} ", check));
                    self.list_item_to_markdown(output, &ListItem::new(item.content.clone()), "");
                }
            }

            BlockNode::ThematicBreak { .. } => {
                output.push_str("---");
            }

            BlockNode::Table { header, rows, .. } => {
                // Header row
                output.push('|');
                for cell in header {
                    output.push(' ');
                    self.inline_to_markdown(output, &cell.content);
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

                // Data rows
                for row in rows {
                    output.push('|');
                    for cell in row {
                        output.push(' ');
                        self.inline_to_markdown(output, &cell.content);
                        output.push(' ');
                        output.push('|');
                    }
                    output.push('\n');
                }
            }

            BlockNode::RawHtml { content, .. } => {
                output.push_str(content);
            }

            BlockNode::MathBlock { content, .. } => {
                output.push_str("$$\n");
                output.push_str(content);
                if !content.ends_with('\n') {
                    output.push('\n');
                }
                output.push_str("$$");
            }
        }
    }

    /// Convert list item to Markdown
    fn list_item_to_markdown(&self, output: &mut String, item: &ListItem, indent: &str) {
        if item.children.len() == 1 {
            if let BlockNode::Paragraph { content, .. } = &item.children[0] {
                self.inline_to_markdown(output, content);
                output.push('\n');
                return;
            }
        }

        for (i, child) in item.children.iter().enumerate() {
            if i == 0 {
                self.block_to_markdown(output, child);
            } else {
                output.push_str(indent);
                output.push_str("  ");
                let mut block_text = String::new();
                self.block_to_markdown(&mut block_text, child);
                output.push_str(&block_text);
            }
        }
    }

    /// Convert inline nodes to Markdown
    fn inline_to_markdown(&self, output: &mut String, nodes: &[InlineNode]) {
        for node in nodes {
            self.inline_node_to_markdown(output, node);
        }
    }

    /// Convert a single inline node to Markdown
    fn inline_node_to_markdown(&self, output: &mut String, node: &InlineNode) {
        match node {
            InlineNode::Text { content, .. } => {
                output.push_str(content);
            }

            InlineNode::Emphasis { content, .. } => {
                output.push('*');
                self.inline_to_markdown(output, content);
                output.push('*');
            }

            InlineNode::Strong { content, .. } => {
                output.push_str("**");
                self.inline_to_markdown(output, content);
                output.push_str("**");
            }

            InlineNode::Strikethrough { content, .. } => {
                output.push_str("~~");
                self.inline_to_markdown(output, content);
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
                self.inline_to_markdown(output, text);
                output.push(']');
                output.push('(');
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
                output.push(']');
                output.push('(');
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
                self.inline_to_markdown(output, content);
                output.push_str("==");
            }

            InlineNode::Subscript { content, .. } => {
                output.push('~');
                self.inline_to_markdown(output, content);
                output.push('~');
            }

            InlineNode::Superscript { content, .. } => {
                output.push('^');
                self.inline_to_markdown(output, content);
                output.push('^');
            }
        }
    }

    // ============ Editing Operations ============

    /// Insert text at cursor position
    pub fn insert_text(&mut self, text: &str) -> Result<()> {
        self.save_history();
        // Implementation would modify the AST at cursor position
        self.is_modified = true;
        Ok(())
    }

    /// Delete text at cursor or selection
    pub fn delete(&mut self) -> Result<()> {
        if let Some(sel) = &self.selection {
            self.save_history();
            // Delete selected content
            self.is_modified = true;
            self.selection = None;
        }
        Ok(())
    }

    /// Apply formatting to selection or cursor
    pub fn apply_format(&mut self, format: FormatType) -> Result<()> {
        self.save_history();
        // Apply formatting (bold, italic, etc.)
        self.is_modified = true;
        Ok(())
    }

    /// Insert a block element at cursor
    pub fn insert_block(&mut self, block: BlockNode) -> Result<()> {
        self.save_history();
        self.document.push_block(block);
        self.is_modified = true;
        Ok(())
    }

    /// Move cursor to position
    pub fn move_cursor(&mut self, position: CursorPosition) {
        self.cursor = position;
        self.selection = None;
    }

    /// Set selection range
    pub fn set_selection(&mut self, start: CursorPosition, end: CursorPosition) {
        self.selection = Some(Selection { start, end });
    }

    /// Undo last operation
    pub fn undo(&mut self) -> Result<()> {
        if let Some(state) = self.history.undo() {
            self.document = state;
            self.is_modified = true;
        }
        Ok(())
    }

    /// Redo last undone operation
    pub fn redo(&mut self) -> Result<()> {
        if let Some(state) = self.history.redo() {
            self.document = state;
            self.is_modified = true;
        }
        Ok(())
    }

    /// Save current state to history
    fn save_history(&mut self) {
        self.history.push(self.document.clone());
    }
}

impl Default for EditableDocument {
    fn default() -> Self {
        Self::new()
    }
}

/// Cursor position in the document
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct CursorPosition {
    /// Block index
    pub block_index: usize,
    /// Inline node index within block
    pub inline_index: usize,
    /// Character offset within inline node
    pub offset: usize,
}

/// Selection range
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Selection {
    pub start: CursorPosition,
    pub end: CursorPosition,
}

/// Format types that can be applied
#[derive(Debug, Clone, PartialEq)]
pub enum FormatType {
    Bold,
    Italic,
    Strikethrough,
    Code,
    Link,
    Heading(u8),
    BlockQuote,
    UnorderedList,
    OrderedList,
    TaskList,
    CodeBlock(Option<String>),
}

/// Edit history for undo/redo
#[derive(Debug, Clone)]
pub struct EditHistory {
    states: Vec<Document>,
    current_index: usize,
    max_size: usize,
}

impl EditHistory {
    pub fn new() -> Self {
        Self {
            states: Vec::new(),
            current_index: 0,
            max_size: 100,
        }
    }

    pub fn push(&mut self, state: Document) {
        // Remove redo states if we're in the middle of the history
        if self.current_index < self.states.len() {
            self.states.truncate(self.current_index);
        }

        self.states.push(state);
        self.current_index += 1;

        // Limit history size
        if self.states.len() > self.max_size {
            self.states.remove(0);
            self.current_index -= 1;
        }
    }

    pub fn undo(&mut self) -> Option<Document> {
        if self.current_index > 1 {
            self.current_index -= 1;
            // Return the previous state
            self.states.get(self.current_index - 1).cloned()
        } else {
            None
        }
    }

    pub fn redo(&mut self) -> Option<Document> {
        if self.current_index < self.states.len() {
            let doc = self.states.get(self.current_index).cloned();
            self.current_index += 1;
            doc
        } else {
            None
        }
    }

    pub fn can_undo(&self) -> bool {
        self.current_index > 1
    }

    pub fn can_redo(&self) -> bool {
        self.current_index < self.states.len()
    }
}

impl Default for EditHistory {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_document() {
        let doc = EditableDocument::new();
        assert!(doc.file_path.is_none());
        assert!(!doc.is_modified);
    }

    #[test]
    fn test_from_markdown() {
        let doc = EditableDocument::from_markdown("# Hello\n\nWorld").unwrap();
        assert_eq!(doc.document.children.len(), 2);
    }

    #[test]
    fn test_to_markdown() {
        let doc = EditableDocument::from_markdown("# Hello\n\nWorld").unwrap();
        let md = doc.to_markdown();
        assert!(md.contains("# Hello"));
        assert!(md.contains("World"));
    }

    #[test]
    fn test_history_undo_redo() {
        let mut history = EditHistory::new();
        let doc1 = Document::new().with_title("First");
        let doc2 = Document::new().with_title("Second");

        history.push(doc1.clone());
        history.push(doc2.clone());

        assert!(history.can_undo());

        let undone = history.undo().unwrap();
        assert_eq!(undone.title, Some("First".to_string()));

        let redone = history.redo().unwrap();
        assert_eq!(redone.title, Some("Second".to_string()));
    }
}
