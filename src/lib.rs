//! Main library entry point for typora-rust
//!
//! A WYSIWYG Markdown editor built with Rust

pub mod editor;
pub mod export;
pub mod fs;
pub mod gui;
pub mod parser;
pub mod renderer;
pub mod themes;

use editor::EditableDocument;
use std::path::Path;

/// Re-export commonly used types
pub use anyhow::{Error, Result};

/// Create a new empty document
pub fn create_document() -> EditableDocument {
    EditableDocument::new()
}

/// Open a document from Markdown text
pub fn open_from_markdown(text: &str) -> Result<EditableDocument> {
    EditableDocument::from_markdown(text)
}

/// Open a document from a file
pub async fn open_from_file(path: &Path) -> Result<EditableDocument> {
    EditableDocument::from_file(path).await
}

/// Library version
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Library name
pub const NAME: &str = env!("CARGO_PKG_NAME");
