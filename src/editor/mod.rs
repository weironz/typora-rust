//! WYSIWYG Editor core module
//!
//! This module provides the core editing functionality for the Markdown editor,
//! including document management, cursor handling, and editing operations.

pub mod document;
pub mod commands;
pub mod cursor;
pub mod selection;

pub use document::{EditableDocument, FormatType, CursorPosition, Selection};
pub use commands::CommandManager;
pub use cursor::CursorManager;
pub use selection::SelectionManager;
