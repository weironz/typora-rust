//! Selection management for the editor

use crate::editor::document::{CursorPosition, Selection};
use crate::parser::ast::*;

/// Manages text selection
pub struct SelectionManager {
    selection: Option<Selection>,
    anchor: Option<CursorPosition>,
}

impl SelectionManager {
    pub fn new() -> Self {
        Self {
            selection: None,
            anchor: None,
        }
    }

    /// Get current selection
    pub fn selection(&self) -> Option<Selection> {
        self.selection
    }

    /// Check if there's an active selection
    pub fn has_selection(&self) -> bool {
        self.selection.is_some()
    }

    /// Start a new selection at position
    pub fn start_selection(&mut self, position: CursorPosition) {
        self.anchor = Some(position);
        self.selection = Some(Selection {
            start: position,
            end: position,
        });
    }

    /// Extend selection to position
    pub fn extend_selection(&mut self, position: CursorPosition) {
        if let Some(anchor) = self.anchor {
            let (start, end) = if Self::position_less(position, anchor) {
                (position, anchor)
            } else {
                (anchor, position)
            };

            self.selection = Some(Selection { start, end });
        } else {
            self.start_selection(position);
        }
    }

    /// Clear the selection
    pub fn clear_selection(&mut self) {
        self.selection = None;
        self.anchor = None;
    }

    /// Select all content
    pub fn select_all(&mut self, document: &Document) {
        let start = CursorPosition::default();
        let end = if let Some(last) = document.children.last() {
            CursorPosition {
                block_index: document.children.len() - 1,
                inline_index: 0,
                offset: self.get_block_length(last),
            }
        } else {
            CursorPosition::default()
        };

        self.anchor = Some(start);
        self.selection = Some(Selection { start, end });
    }

    /// Select word at position
    pub fn select_word_at(&mut self, position: CursorPosition, document: &Document) {
        // Find word boundaries at position
        if let Some(block) = document.children.get(position.block_index) {
            let (start, end) = self.find_word_boundaries(block, position);
            self.anchor = Some(start);
            self.selection = Some(Selection { start, end });
        }
    }

    /// Select line at position
    pub fn select_line_at(&mut self, position: CursorPosition) {
        let start = CursorPosition {
            block_index: position.block_index,
            inline_index: 0,
            offset: 0,
        };

        let end = CursorPosition {
            block_index: position.block_index,
            inline_index: 0,
            offset: usize::MAX,
        };

        self.anchor = Some(start);
        self.selection = Some(Selection { start, end });
    }

    /// Get selected text as string
    pub fn get_selected_text(&self, document: &Document) -> String {
        let mut result = String::new();

        if let Some(sel) = self.selection {
            for block_idx in sel.start.block_index..=sel.end.block_index {
                if let Some(block) = document.children.get(block_idx) {
                    if block_idx == sel.start.block_index && block_idx == sel.end.block_index {
                        // Selection within single block
                        result.push_str(&self.extract_block_text(block, sel.start.offset, sel.end.offset));
                    } else if block_idx == sel.start.block_index {
                        // First block
                        result.push_str(&self.extract_block_text(block, sel.start.offset, usize::MAX));
                        result.push('\n');
                    } else if block_idx == sel.end.block_index {
                        // Last block
                        result.push_str(&self.extract_block_text(block, 0, sel.end.offset));
                    } else {
                        // Middle block - take all
                        result.push_str(&self.get_block_text(block));
                        result.push('\n');
                    }
                }
            }
        }

        result
    }

    /// Compare two positions
    fn position_less(a: CursorPosition, b: CursorPosition) -> bool {
        if a.block_index != b.block_index {
            a.block_index < b.block_index
        } else if a.inline_index != b.inline_index {
            a.inline_index < b.inline_index
        } else {
            a.offset < b.offset
        }
    }

    /// Get block text
    fn get_block_text(&self, block: &BlockNode) -> String {
        match block {
            BlockNode::Paragraph { content, .. } => {
                content.iter().map(|n| self.get_inline_text(n)).collect()
            }
            BlockNode::Heading { content, .. } => {
                content.iter().map(|n| self.get_inline_text(n)).collect()
            }
            BlockNode::CodeBlock { content, .. } => content.clone(),
            _ => String::new(),
        }
    }

    /// Get inline text
    fn get_inline_text(&self, inline: &InlineNode) -> String {
        match inline {
            InlineNode::Text { content, .. } => content.clone(),
            InlineNode::Code { content, .. } => content.clone(),
            InlineNode::Emphasis { content, .. }
            | InlineNode::Strong { content, .. }
            | InlineNode::Strikethrough { content, .. } => {
                content.iter().map(|n| self.get_inline_text(n)).collect()
            }
            InlineNode::Link { text, .. } => text.iter().map(|n| self.get_inline_text(n)).collect(),
            InlineNode::Image { alt, .. } => alt.clone(),
            InlineNode::LineBreak { .. } => "\n".to_string(),
            _ => String::new(),
        }
    }

    /// Extract portion of block text
    fn extract_block_text(&self, block: &BlockNode, start: usize, end: usize) -> String {
        let text = self.get_block_text(block);
        let start = start.min(text.len());
        let end = end.min(text.len());
        text[start..end].to_string()
    }

    /// Get block length
    fn get_block_length(&self, block: &BlockNode) -> usize {
        self.get_block_text(block).len()
    }

    /// Find word boundaries at position
    fn find_word_boundaries(
        &self,
        block: &BlockNode,
        position: CursorPosition,
    ) -> (CursorPosition, CursorPosition) {
        // Simple word boundary detection
        let text = self.get_block_text(block);
        let pos = position.offset.min(text.len());

        let mut start = pos;
        let mut end = pos;

        // Find start of word
        while start > 0 && self.is_word_char(text.chars().nth(start - 1).unwrap_or(' ')) {
            start -= 1;
        }

        // Find end of word
        while end < text.len() && self.is_word_char(text.chars().nth(end).unwrap_or(' ')) {
            end += 1;
        }

        (
            CursorPosition {
                block_index: position.block_index,
                inline_index: position.inline_index,
                offset: start,
            },
            CursorPosition {
                block_index: position.block_index,
                inline_index: position.inline_index,
                offset: end,
            },
        )
    }

    /// Check if character is part of a word
    fn is_word_char(&self, c: char) -> bool {
        c.is_alphanumeric() || c == '_'
    }
}

impl Default for SelectionManager {
    fn default() -> Self {
        Self::new()
    }
}
