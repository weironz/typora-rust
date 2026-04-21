//! Renderer module for converting AST to various output formats

pub mod html;

pub use html::{render_to_html, HtmlRenderer, RenderConfig};
