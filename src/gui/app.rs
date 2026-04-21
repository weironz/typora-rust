//! Main egui application for Markdown editor

use crate::editor::EditableDocument;
use crate::parser::ast::*;
use eframe::egui;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};

/// Message type for async file operations
#[derive(Debug)]
enum FileMessage {
    Opened(Result<EditableDocument, String>),
    Saved(Result<(), String>),
}

/// Main application state
pub struct MarkdownEditorApp {
    /// Current document
    document: EditableDocument,
    /// Raw markdown content (for editing)
    markdown_content: String,
    /// Current mode: Edit, Preview, or Split
    edit_mode: EditMode,
    /// File channel for async operations
    file_receiver: Receiver<FileMessage>,
    file_sender: Sender<FileMessage>,
    /// Status message
    status_message: Option<(String, std::time::Instant)>,
    /// Whether to show file dialog
    show_open_dialog: bool,
    /// Whether to show save dialog
    show_save_dialog: bool,
    /// Dialog text buffer
    dialog_text: String,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum EditMode {
    Edit,
    Preview,
    Split,
}

impl MarkdownEditorApp {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let (sender, receiver) = channel();
        let document = EditableDocument::new();
        let markdown = document.to_markdown();

        Self {
            document,
            markdown_content: markdown,
            edit_mode: EditMode::Split,
            file_receiver: receiver,
            file_sender: sender,
            status_message: None,
            show_open_dialog: false,
            show_save_dialog: false,
            dialog_text: String::new(),
        }
    }

    /// Update preview from current markdown
    fn update_preview(&mut self) {
        match EditableDocument::from_markdown(&self.markdown_content) {
            Ok(doc) => {
                self.document = doc;
            }
            Err(e) => {
                self.set_status(format!("Parse error: {}", e));
            }
        }
    }

    /// Set status message with timeout
    fn set_status(&mut self, msg: impl Into<String>) {
        self.status_message = Some((msg.into(), std::time::Instant::now()));
    }

    /// Check and clear expired status
    fn update_status(&mut self) {
        if let Some((_, time)) = &self.status_message {
            if time.elapsed().as_secs() > 3 {
                self.status_message = None;
            }
        }
    }

    /// Handle file open
    fn open_file(&mut self, path: PathBuf) {
        let sender = self.file_sender.clone();
        std::thread::spawn(move || {
            let rt = tokio::runtime::Runtime::new().unwrap();
            let result = rt.block_on(async {
                EditableDocument::from_file(&path).await
            });
            sender.send(FileMessage::Opened(
                result.map_err(|e| e.to_string())
            )).ok();
        });
    }

    /// Handle file save
    fn save_file(&mut self, path: PathBuf) {
        let mut doc = self.document.clone();
        let sender = self.file_sender.clone();
        std::thread::spawn(move || {
            let rt = tokio::runtime::Runtime::new().unwrap();
            let result = rt.block_on(async {
                doc.save_as(&path).await
            });
            sender.send(FileMessage::Saved(
                result.map_err(|e| e.to_string())
            )).ok();
        });
    }

    /// Check file operation results
    fn check_file_messages(&mut self) {
        while let Ok(msg) = self.file_receiver.try_recv() {
            match msg {
                FileMessage::Opened(result) => {
                    match result {
                        Ok(doc) => {
                            self.markdown_content = doc.to_markdown();
                            self.document = doc;
                            self.update_preview();
                            self.set_status("File opened successfully");
                        }
                        Err(e) => {
                            self.set_status(format!("Error opening file: {}", e));
                        }
                    }
                }
                FileMessage::Saved(result) => {
                    match result {
                        Ok(_) => {
                            self.set_status("File saved successfully");
                        }
                        Err(e) => {
                            self.set_status(format!("Error saving file: {}", e));
                        }
                    }
                }
            }
        }
    }

    /// Render toolbar
    fn render_toolbar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            // File operations
            if ui.button("📂 Open").clicked() {
                self.show_open_dialog = true;
                self.dialog_text.clear();
            }
            if ui.button("💾 Save").clicked() {
                if self.document.file_path.is_some() {
                    self.save_file(self.document.file_path.clone().unwrap());
                } else {
                    self.show_save_dialog = true;
                    self.dialog_text.clear();
                }
            }
            if ui.button("💾 Save As...").clicked() {
                self.show_save_dialog = true;
                self.dialog_text.clear();
            }

            ui.separator();

            // Edit mode toggle
            ui.label("View:");
            ui.selectable_value(&mut self.edit_mode, EditMode::Edit, "✏️ Edit");
            ui.selectable_value(&mut self.edit_mode, EditMode::Preview, "👁 Preview");
            ui.selectable_value(&mut self.edit_mode, EditMode::Split, "↔️ Split");

            ui.separator();

            // Format buttons
            if ui.button("𝗕").on_hover_text("Bold").clicked() {
                self.insert_format("**", "**");
            }
            if ui.button("𝑰").on_hover_text("Italic").clicked() {
                self.insert_format("*", "*");
            }
            if ui.button("📝").on_hover_text("Heading").clicked() {
                self.insert_at_line_start("# ");
            }
            if ui.button("❝").on_hover_text("Quote").clicked() {
                self.insert_at_line_start("> ");
            }
            if ui.button("•").on_hover_text("List").clicked() {
                self.insert_at_line_start("- ");
            }
            if ui.button("```").on_hover_text("Code Block").clicked() {
                self.insert_format("```\n", "\n```");
            }
            if ui.button("🔗").on_hover_text("Link").clicked() {
                self.insert_format("[", "](url)");
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if let Some((msg, _)) = &self.status_message {
                    ui.label(egui::RichText::new(msg).color(egui::Color32::GREEN));
                }
            });
        });
    }

    /// Insert formatting around selection or at cursor
    fn insert_format(&mut self, prefix: &str, suffix: &str) {
        self.markdown_content = format!("{}{}{}", prefix, self.markdown_content, suffix);
        self.update_preview();
    }

    /// Insert at line start
    fn insert_at_line_start(&mut self, text: &str) {
        self.markdown_content = format!("{}{}", text, self.markdown_content);
        self.update_preview();
    }

    /// Render file dialogs
    fn render_dialogs(&mut self, ctx: &egui::Context) {
        if self.show_open_dialog {
            egui::Window::new("Open File")
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.label("File path:");
                    ui.text_edit_singleline(&mut self.dialog_text);
                    ui.horizontal(|ui| {
                        if ui.button("Open").clicked() {
                            let path = PathBuf::from(&self.dialog_text);
                            self.open_file(path);
                            self.show_open_dialog = false;
                        }
                        if ui.button("Cancel").clicked() {
                            self.show_open_dialog = false;
                        }
                    });
                });
        }

        if self.show_save_dialog {
            egui::Window::new("Save File")
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.label("File path:");
                    ui.text_edit_singleline(&mut self.dialog_text);
                    ui.horizontal(|ui| {
                        if ui.button("Save").clicked() {
                            let path = PathBuf::from(&self.dialog_text);
                            self.save_file(path);
                            self.show_save_dialog = false;
                        }
                        if ui.button("Cancel").clicked() {
                            self.show_save_dialog = false;
                        }
                    });
                });
        }
    }
}

impl eframe::App for MarkdownEditorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.check_file_messages();
        self.update_status();
        self.render_dialogs(ctx);

        egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
            self.render_toolbar(ui);
        });

        match self.edit_mode {
            EditMode::Edit => {
                egui::CentralPanel::default().show(ctx, |ui| {
                    ui.heading("Editor");
                    let response = ui.add(
                        egui::TextEdit::multiline(&mut self.markdown_content)
                            .font(egui::TextStyle::Monospace)
                            .code_editor()
                            .desired_rows(40)
                            .lock_focus(true)
                            .desired_width(f32::INFINITY),
                    );
                    if response.changed() {
                        self.update_preview();
                    }
                });
            }
            EditMode::Preview => {
                egui::CentralPanel::default().show(ctx, |ui| {
                    ui.heading("Preview");
                    render_document_preview(ui, &self.document.document);
                });
            }
            EditMode::Split => {
                egui::SidePanel::left("editor_panel")
                    .default_width(500.0)
                    .show(ctx, |ui| {
                        ui.heading("Editor");
                        let response = ui.add(
                            egui::TextEdit::multiline(&mut self.markdown_content)
                                .font(egui::TextStyle::Monospace)
                                .code_editor()
                                .desired_rows(40)
                                .lock_focus(true)
                                .desired_width(f32::INFINITY),
                        );
                        if response.changed() {
                            self.update_preview();
                        }
                    });

                egui::CentralPanel::default().show(ctx, |ui| {
                    ui.heading("Preview");
                    render_document_preview(ui, &self.document.document);
                });
            }
        }
    }
}

/// Render document preview using egui
fn render_document_preview(ui: &mut egui::Ui, document: &Document) {
    egui::ScrollArea::vertical().show(ui, |ui| {
        for block in &document.children {
            render_block(ui, block);
            ui.add_space(8.0);
        }
    });
}

/// Render a block element
fn render_block(ui: &mut egui::Ui, block: &BlockNode) {
    match block {
        BlockNode::Paragraph { content, .. } => {
            let text = build_rich_text(content, TextStyle::Normal);
            ui.label(text);
        }

        BlockNode::Heading { level, content, .. } => {
            let size = match level {
                1 => 32.0,
                2 => 28.0,
                3 => 24.0,
                4 => 20.0,
                5 => 18.0,
                _ => 16.0,
            };
            let text = build_rich_text(content, TextStyle::Heading(*level));
            ui.label(text.size(size).strong());
        }

        BlockNode::BlockQuote { children, .. } => {
            ui.group(|ui| {
                ui.horizontal(|ui| {
                    ui.label("│");
                    ui.vertical(|ui| {
                        for child in children {
                            render_block(ui, child);
                        }
                    });
                });
            });
        }

        BlockNode::CodeBlock { language, content, .. } => {
            ui.group(|ui| {
                if let Some(lang) = language {
                    ui.label(format!("📄 {}", lang));
                    ui.separator();
                }
                ui.add(
                    egui::TextEdit::multiline(&mut content.as_str())
                        .font(egui::TextStyle::Monospace)
                        .interactive(false)
                        .desired_width(f32::INFINITY),
                );
            });
        }

        BlockNode::OrderedList { start_number, items, .. } => {
            for (i, item) in items.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(format!("{}.", start_number + i as u32));
                    ui.vertical(|ui| {
                        for child in &item.children {
                            render_block(ui, child);
                        }
                    });
                });
            }
        }

        BlockNode::UnorderedList { items, .. } => {
            for item in items {
                ui.horizontal(|ui| {
                    ui.label("•");
                    ui.vertical(|ui| {
                        for child in &item.children {
                            render_block(ui, child);
                        }
                    });
                });
            }
        }

        BlockNode::TaskList { items, .. } => {
            for item in items {
                ui.horizontal(|ui| {
                    let checkbox = if item.checked { "☑" } else { "☐" };
                    ui.label(checkbox);
                    ui.vertical(|ui| {
                        for child in &item.content {
                            render_block(ui, child);
                        }
                    });
                });
            }
        }

        BlockNode::ThematicBreak { .. } => {
            ui.separator();
        }

        BlockNode::Table { header, rows, .. } => {
            egui::Grid::new("table").show(ui, |ui| {
                // Header
                for cell in header {
                    ui.label(egui::RichText::new(extract_text(&cell.content)).strong());
                }
                ui.end_row();

                // Rows
                for row in rows {
                    for cell in row {
                        ui.label(extract_text(&cell.content));
                    }
                    ui.end_row();
                }
            });
        }

        BlockNode::RawHtml { content, .. } => {
            ui.monospace(content);
        }

        BlockNode::MathBlock { content, .. } => {
            ui.group(|ui| {
                ui.label("📐 Math");
                ui.monospace(content);
            });
        }
    }
}

#[derive(Clone, Copy)]
enum TextStyle {
    Normal,
    Heading(u8),
}

/// Build rich text from inline nodes
fn build_rich_text(nodes: &[InlineNode], style: TextStyle) -> egui::RichText {
    let mut text = String::new();
    for node in nodes {
        append_inline_text(&mut text, node);
    }

    let mut rich = egui::RichText::new(text);
    match style {
        TextStyle::Heading(_) => {
            rich = rich.strong();
        }
        TextStyle::Normal => {}
    }
    rich
}

/// Append inline node text to string
fn append_inline_text(output: &mut String, node: &InlineNode) {
    match node {
        InlineNode::Text { content, .. } => {
            output.push_str(content);
        }

        InlineNode::Emphasis { content, .. } => {
            output.push('*');
            for child in content {
                append_inline_text(output, child);
            }
            output.push('*');
        }

        InlineNode::Strong { content, .. } => {
            for child in content {
                append_inline_text(output, child);
            }
        }

        InlineNode::Strikethrough { content, .. } => {
            output.push('~');
            for child in content {
                append_inline_text(output, child);
            }
            output.push('~');
        }

        InlineNode::Code { content, .. } => {
            output.push('`');
            output.push_str(content);
            output.push('`');
        }

        InlineNode::LineBreak { .. } => {
            output.push('\n');
        }

        InlineNode::Link { text, url, .. } => {
            output.push('[');
            for child in text {
                append_inline_text(output, child);
            }
            output.push_str("](");
            output.push_str(url);
            output.push(')');
        }

        InlineNode::Image { alt, url, .. } => {
            output.push_str("![");
            output.push_str(alt);
            output.push_str("](");
            output.push_str(url);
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
            for child in content {
                append_inline_text(output, child);
            }
            output.push_str("==");
        }

        InlineNode::Subscript { content, .. } => {
            output.push('~');
            for child in content {
                append_inline_text(output, child);
            }
            output.push('~');
        }

        InlineNode::Superscript { content, .. } => {
            output.push('^');
            for child in content {
                append_inline_text(output, child);
            }
            output.push('^');
        }
    }
}

/// Extract plain text from inline nodes
fn extract_text(nodes: &[InlineNode]) -> String {
    let mut text = String::new();
    for node in nodes {
        append_inline_text(&mut text, node);
    }
    text
}
