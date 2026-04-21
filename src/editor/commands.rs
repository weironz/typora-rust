//! Editor commands - implements the command pattern for undo/redo support

use crate::editor::document::EditableDocument;
use crate::parser::ast::*;
use anyhow::Result;

/// A command that can be executed, undone, and redone
trait Command: Send + Sync {
    /// Execute the command
    fn execute(&self, doc: &mut EditableDocument) -> Result<()>;

    /// Undo the command
    fn undo(&self, doc: &mut EditableDocument) -> Result<()>;

    /// Get command description for display
    fn description(&self) -> &str;
}

/// Command manager that handles command execution and history
pub struct CommandManager {
    history: Vec<Box<dyn Command>>,
    current_index: usize,
    max_history: usize,
}

impl CommandManager {
    pub fn new() -> Self {
        Self {
            history: Vec::new(),
            current_index: 0,
            max_history: 100,
        }
    }

    /// Execute a command and add it to history
    pub fn execute(&mut self, doc: &mut EditableDocument, command: Box<dyn Command>) -> Result<()> {
        command.execute(doc)?;

        // Remove redo history if we were in the middle
        if self.current_index < self.history.len() {
            self.history.truncate(self.current_index);
        }

        self.history.push(command);
        self.current_index += 1;

        // Trim history if needed
        if self.history.len() > self.max_history {
            self.history.remove(0);
            self.current_index -= 1;
        }

        Ok(())
    }

    /// Undo the last command
    pub fn undo(&mut self, doc: &mut EditableDocument) -> Result<bool> {
        if self.current_index == 0 {
            return Ok(false);
        }

        self.current_index -= 1;
        if let Some(cmd) = self.history.get(self.current_index) {
            cmd.undo(doc)?;
        }

        Ok(true)
    }

    /// Redo the last undone command
    pub fn redo(&mut self, doc: &mut EditableDocument) -> Result<bool> {
        if self.current_index >= self.history.len() {
            return Ok(false);
        }

        if let Some(cmd) = self.history.get(self.current_index) {
            cmd.execute(doc)?;
        }
        self.current_index += 1;

        Ok(true)
    }

    /// Check if undo is available
    pub fn can_undo(&self) -> bool {
        self.current_index > 0
    }

    /// Check if redo is available
    pub fn can_redo(&self) -> bool {
        self.current_index < self.history.len()
    }

    /// Clear all history
    pub fn clear(&mut self) {
        self.history.clear();
        self.current_index = 0;
    }
}

impl Default for CommandManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Command to insert text at cursor position
struct InsertTextCommand {
    position: usize,
    text: String,
}

impl InsertTextCommand {
    fn new(position: usize, text: impl Into<String>) -> Self {
        Self {
            position,
            text: text.into(),
        }
    }
}

impl Command for InsertTextCommand {
    fn execute(&self, doc: &mut EditableDocument) -> Result<()> {
        // Implementation would insert text at position
        doc.is_modified = true;
        Ok(())
    }

    fn undo(&self, doc: &mut EditableDocument) -> Result<()> {
        // Implementation would delete text at position
        doc.is_modified = true;
        Ok(())
    }

    fn description(&self) -> &str {
        "insert text"
    }
}

/// Command to delete text range
struct DeleteRangeCommand {
    start: usize,
    end: usize,
    deleted_text: Option<String>,
}

impl DeleteRangeCommand {
    fn new(start: usize, end: usize) -> Self {
        Self {
            start,
            end,
            deleted_text: None,
        }
    }
}

impl Command for DeleteRangeCommand {
    fn execute(&self, doc: &mut EditableDocument) -> Result<()> {
        // Save deleted text for undo
        // Delete text from start to end
        doc.is_modified = true;
        Ok(())
    }

    fn undo(&self, doc: &mut EditableDocument) -> Result<()> {
        // Restore deleted text
        if let Some(text) = &self.deleted_text {
            // Insert text back at start position
        }
        doc.is_modified = true;
        Ok(())
    }

    fn description(&self) -> &str {
        "delete text"
    }
}

/// Command to format text
struct FormatCommand {
    start: usize,
    end: usize,
    format_type: FormatType,
}

#[derive(Clone, Copy)]
enum FormatType {
    Bold,
    Italic,
    Strikethrough,
    Code,
}

impl Command for FormatCommand {
    fn execute(&self, doc: &mut EditableDocument) -> Result<()> {
        // Apply formatting to range
        doc.is_modified = true;
        Ok(())
    }

    fn undo(&self, doc: &mut EditableDocument) -> Result<()> {
        // Remove formatting from range
        doc.is_modified = true;
        Ok(())
    }

    fn description(&self) -> &str {
        match self.format_type {
            FormatType::Bold => "apply bold",
            FormatType::Italic => "apply italic",
            FormatType::Strikethrough => "apply strikethrough",
            FormatType::Code => "apply code",
        }
    }
}

/// Command to insert a block element
struct InsertBlockCommand {
    position: usize,
    block: BlockNode,
}

impl InsertBlockCommand {
    fn new(position: usize, block: BlockNode) -> Self {
        Self { position, block }
    }
}

impl Command for InsertBlockCommand {
    fn execute(&self, doc: &mut EditableDocument) -> Result<()> {
        if self.position <= doc.document.children.len() {
            doc.document.children.insert(self.position, self.block.clone());
        }
        doc.is_modified = true;
        Ok(())
    }

    fn undo(&self, doc: &mut EditableDocument) -> Result<()> {
        if self.position < doc.document.children.len() {
            doc.document.children.remove(self.position);
        }
        doc.is_modified = true;
        Ok(())
    }

    fn description(&self) -> &str {
        "insert block"
    }
}
