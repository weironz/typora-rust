//! Markdown Abstract Syntax Tree (AST) definitions
//!
//! This module defines the core data structures for representing Markdown documents
//! in a structured, editable format suitable for WYSIWYG editing.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// Unique identifier for document nodes
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct NodeId(pub Uuid);

impl NodeId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

impl Default for NodeId {
    fn default() -> Self {
        Self::new()
    }
}

/// A complete Markdown document
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Document {
    pub id: NodeId,
    pub title: Option<String>,
    pub children: Vec<BlockNode>,
    pub metadata: DocumentMetadata,
}

impl Document {
    pub fn new() -> Self {
        Self {
            id: NodeId::new(),
            title: None,
            children: Vec::new(),
            metadata: DocumentMetadata::default(),
        }
    }

    pub fn with_title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn push_block(&mut self, block: BlockNode) {
        self.children.push(block);
    }
}

impl Default for Document {
    fn default() -> Self {
        Self::new()
    }
}

/// Document-level metadata (YAML frontmatter)
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct DocumentMetadata {
    pub properties: HashMap<String, serde_json::Value>,
}

/// Block-level elements (can contain inline elements)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum BlockNode {
    /// Paragraph containing inline content
    Paragraph {
        id: NodeId,
        content: Vec<InlineNode>,
    },

    /// Heading with level 1-6
    Heading {
        id: NodeId,
        level: u8, // 1-6
        content: Vec<InlineNode>,
    },

    /// Block quote containing other blocks
    BlockQuote {
        id: NodeId,
        children: Vec<BlockNode>,
    },

    /// Code block with optional language
    CodeBlock {
        id: NodeId,
        language: Option<String>,
        content: String,
        meta: Option<String>,
    },

    /// Ordered list
    OrderedList {
        id: NodeId,
        start_number: u32,
        items: Vec<ListItem>,
    },

    /// Unordered list
    UnorderedList {
        id: NodeId,
        items: Vec<ListItem>,
    },

    /// Task list (GFM)
    TaskList {
        id: NodeId,
        items: Vec<TaskItem>,
    },

    /// Thematic break / horizontal rule
    ThematicBreak { id: NodeId },

    /// Table (GFM)
    Table {
        id: NodeId,
        header: Vec<TableCell>,
        rows: Vec<Vec<TableCell>>,
        alignments: Vec<ColumnAlignment>,
    },

    /// Raw HTML block
    RawHtml {
        id: NodeId,
        content: String,
    },

    /// Math block (LaTeX display math)
    MathBlock {
        id: NodeId,
        content: String,
    },
}

impl BlockNode {
    pub fn id(&self) -> NodeId {
        match self {
            BlockNode::Paragraph { id, .. } => *id,
            BlockNode::Heading { id, .. } => *id,
            BlockNode::BlockQuote { id, .. } => *id,
            BlockNode::CodeBlock { id, .. } => *id,
            BlockNode::OrderedList { id, .. } => *id,
            BlockNode::UnorderedList { id, .. } => *id,
            BlockNode::TaskList { id, .. } => *id,
            BlockNode::ThematicBreak { id } => *id,
            BlockNode::Table { id, .. } => *id,
            BlockNode::RawHtml { id, .. } => *id,
            BlockNode::MathBlock { id, .. } => *id,
        }
    }
}

/// Inline-level elements
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum InlineNode {
    /// Plain text
    Text { id: NodeId, content: String },

    /// Emphasized text (*italic*)
    Emphasis {
        id: NodeId,
        content: Vec<InlineNode>,
    },

    /// Strong text (**bold**)
    Strong {
        id: NodeId,
        content: Vec<InlineNode>,
    },

    /// Strikethrough text (~~deleted~~) (GFM)
    Strikethrough {
        id: NodeId,
        content: Vec<InlineNode>,
    },

    /// Inline code
    Code { id: NodeId, content: String },

    /// Line break (hard or soft)
    LineBreak { id: NodeId },

    /// Link
    Link {
        id: NodeId,
        text: Vec<InlineNode>,
        url: String,
        title: Option<String>,
    },

    /// Image
    Image {
        id: NodeId,
        alt: String,
        url: String,
        title: Option<String>,
    },

    /// Raw HTML inline
    RawHtml { id: NodeId, content: String },

    /// Math inline (LaTeX)
    MathInline { id: NodeId, content: String },

    /// Highlighted text (==mark==) (some extensions)
    Highlight {
        id: NodeId,
        content: Vec<InlineNode>,
    },

    /// Subscript (H~2~O)
    Subscript {
        id: NodeId,
        content: Vec<InlineNode>,
    },

    /// Superscript (x^2^)
    Superscript {
        id: NodeId,
        content: Vec<InlineNode>,
    },
}

impl InlineNode {
    pub fn id(&self) -> NodeId {
        match self {
            InlineNode::Text { id, .. } => *id,
            InlineNode::Emphasis { id, .. } => *id,
            InlineNode::Strong { id, .. } => *id,
            InlineNode::Strikethrough { id, .. } => *id,
            InlineNode::Code { id, .. } => *id,
            InlineNode::LineBreak { id } => *id,
            InlineNode::Link { id, .. } => *id,
            InlineNode::Image { id, .. } => *id,
            InlineNode::RawHtml { id, .. } => *id,
            InlineNode::MathInline { id, .. } => *id,
            InlineNode::Highlight { id, .. } => *id,
            InlineNode::Subscript { id, .. } => *id,
            InlineNode::Superscript { id, .. } => *id,
        }
    }

    /// Create a simple text node
    pub fn text(content: impl Into<String>) -> Self {
        Self::Text {
            id: NodeId::new(),
            content: content.into(),
        }
    }

    /// Create an emphasis node
    pub fn emphasis(children: Vec<InlineNode>) -> Self {
        Self::Emphasis {
            id: NodeId::new(),
            content: children,
        }
    }

    /// Create a strong node
    pub fn strong(children: Vec<InlineNode>) -> Self {
        Self::Strong {
            id: NodeId::new(),
            content: children,
        }
    }
}

/// List item containing block content
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ListItem {
    pub id: NodeId,
    pub children: Vec<BlockNode>,
}

impl ListItem {
    pub fn new(children: Vec<BlockNode>) -> Self {
        Self {
            id: NodeId::new(),
            children,
        }
    }
}

/// Task list item with checkbox state
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TaskItem {
    pub id: NodeId,
    pub checked: bool,
    pub content: Vec<BlockNode>,
}

impl TaskItem {
    pub fn new(checked: bool, content: Vec<BlockNode>) -> Self {
        Self {
            id: NodeId::new(),
            checked,
            content,
        }
    }
}

/// Table cell containing inline content
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TableCell {
    pub id: NodeId,
    pub content: Vec<InlineNode>,
}

impl TableCell {
    pub fn new(content: Vec<InlineNode>) -> Self {
        Self {
            id: NodeId::new(),
            content,
        }
    }
}

/// Column alignment for tables
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum ColumnAlignment {
    Left,
    Center,
    Right,
    None,
}

impl Default for ColumnAlignment {
    fn default() -> Self {
        Self::None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_document() {
        let doc = Document::new().with_title("Test Document");
        assert!(doc.title.is_some());
        assert_eq!(doc.title.unwrap(), "Test Document");
        assert!(doc.children.is_empty());
    }

    #[test]
    fn test_create_paragraph() {
        let para = BlockNode::Paragraph {
            id: NodeId::new(),
            content: vec![InlineNode::text("Hello, world!")],
        };
        assert!(matches!(para, BlockNode::Paragraph { .. }));
    }

    #[test]
    fn test_inline_text() {
        let text = InlineNode::text("Hello");
        assert!(matches!(text, InlineNode::Text { content, .. } if content == "Hello"));
    }

    #[test]
    fn test_node_id_uniqueness() {
        let id1 = NodeId::new();
        let id2 = NodeId::new();
        assert_ne!(id1, id2);
    }
}
