//! GUI frontend for typora-rust using egui
//!
//! Provides a WYSIWYG Markdown editor interface

pub mod app;

pub use app::MarkdownEditorApp;

use anyhow::Result;

/// Run the GUI application
pub fn run() -> Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 800.0])
            .with_min_inner_size([800.0, 600.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Typora Rust - Markdown Editor",
        options,
        Box::new(|cc| Ok(Box::new(MarkdownEditorApp::new(cc)))),
    )
    .map_err(|e| anyhow::anyhow!("GUI error: {}", e))?;

    Ok(())
}
