//! Cursor management for the editor

use crate::editor::document::CursorPosition;
use crate::parser::ast::*;

/// Manages cursor position and movement
pub struct CursorManager {
    position: CursorPosition,
}

impl CursorManager {
    pub fn new() -> Self {
        Self {
            position: CursorPosition::default(),
        }
    }

    /// Get current cursor position
    pub fn position(&self) -> CursorPosition {
        self.position
    }

    /// Set cursor position
    pub fn set_position(&mut self, pos: CursorPosition) {
        self.position = pos;
    }

    /// Move cursor forward
    pub fn move_forward(&mut self, document: &Document, by_word: bool) {
        // Get current block
        if let Some(block) = document.children.get(self.position.block_index) {
            // Move within block or to next block
            // Implementation depends on block structure
        }
    }

    /// Move cursor backward
    pub fn move_backward(&mut self, document: &Document, by_word: bool) {
        // Implementation
    }

    /// Move cursor up
    pub fn move_up(&mut self, document: &Document) {
        if self.position.block_index > 0 {
            self.position.block_index -= 1;
            self.position.inline_index = 0;
            self.position.offset = 0;
        }
    }

    /// Move cursor down
    pub fn move_down(&mut self, document: &Document) {
        if self.position.block_index + 1 < document.children.len() {
            self.position.block_index += 1;
            self.position.inline_index = 0;
            self.position.offset = 0;
        }
    }

    /// Move cursor to line start
    pub fn move_to_line_start(&mut self) {
        self.position.inline_index = 0;
        self.position.offset = 0;
    }

    /// Move cursor to line end
    pub fn move_to_line_end(&mut self, document: &Document) {
        if let Some(block) = document.children.get(self.position.block_index) {
            // Get last inline position in block
            self.position.offset = self.get_block_length(block);
        }
    }

    /// Move cursor to document start
    pub fn move_to_start(&mut self) {
        self.position = CursorPosition::default();
    }

    /// Move cursor to document end
    pub fn move_to_end(&mut self, document: &Document) {
        self.position.block_index = document.children.len().saturating_sub(1);
        self.position.inline_index = 0;
        if let Some(block) = document.children.last() {
            self.position.offset = self.get_block_length(block);
        }
    }

    /// Get length of a block in characters
    fn get_block_length(&self, block: &BlockNode) -> usize {
        match block {
            BlockNode::Paragraph { content, .. } => {
                content.iter().map(|n| self.get_inline_length(n)).sum()
            }
            BlockNode::Heading { content, .. } => {
                content.iter().map(|n| self.get_inline_length(n)).sum()
            }
            BlockNode::CodeBlock { content, .. } => content.len(),
            _ => 0,
        }
    }

    /// Get length of an inline node
    fn get_inline_length(&self, inline: &InlineNode) -> usize {
        match inline {
            InlineNode::Text { content, .. } => content.len(),
            InlineNode::Code { content, .. } => content.len(),
            InlineNode::Emphasis { content, .. }
            | InlineNode::Strong { content, .. }
            | InlineNode::Strikethrough { content, .. }
            | InlineNode::Highlight { content, .. }
            | InlineNode::Subscript { content, .. }
            | InlineNode::Superscript { content, .. } => {
                content.iter().map(|n| self.get_inline_length(n)).sum()
            }
            InlineNode::Link { text, .. } => text.iter().map(|n| self.get_inline_length(n)).sum(),
            InlineNode::Image { alt, .. } => alt.len(),
            InlineNode::LineBreak { .. } => 1,
            InlineNode::RawHtml { content, .. } => content.len(),
            InlineNode::MathInline { content, .. } => content.len(),
        }
    }
}

impl Default for CursorManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Visual position of the cursor (for rendering)
#[derive(Debug, Clone, Copy, Default)]
pub struct VisualPosition {
    pub x: f32,
    pub y: f32,
    pub height: f32,
}

/// Converts document positions to visual positions
pub struct PositionCalculator {
    line_height: f32,
    char_width: f32,
}

impl PositionCalculator {
    pub fn new(line_height: f32, char_width: f32) -> Self {
        Self {
            line_height,
            char_width,
        }
    }

    /// Calculate visual position for a cursor position
    pub fn calculate(&self, position: CursorPosition, document: &Document) -> VisualPosition {
        let y = position.block_index as f32 * self.line_height;
        let x = position.offset as f32 * self.char_width;

        VisualPosition {
            x,
            y,
            height: self.line_height,
        }
    }

    /// Convert screen coordinates to cursor position
    pub fn position_from_point(&self, x: f32, y: f32, document: &Document) -> CursorPosition {
        let block_index = (y / self.line_height) as usize;
        let offset = (x / self.char_width) as usize;

        CursorPosition {
            block_index: block_index.min(document.children.len().saturating_sub(1)),
            inline_index: 0,
            offset,
        }
    }
}
