# Typora-Rust

A WYSIWYG Markdown editor built with Rust, inspired by [Typora](https://typora.io/).

## Features

- **Markdown Parsing**: Full CommonMark + GFM support using pulldown-cmark
- **AST Representation**: Clean, editable document tree with unique IDs
- **HTML Rendering**: Export to HTML with customizable themes
- **WYSIWYG Editor Core**: Document editing with cursor, selection, and undo/redo
- **Theme System**: Light/dark themes with CSS customization
- **File Operations**: Async file I/O with directory browsing
- **Export**: Multiple formats (HTML, Markdown, JSON, Text)

## Architecture

```
typora-rust/
├── src/
│   ├── parser/       # Markdown → AST
│   │   ├── ast.rs    # Document AST types
│   │   └── mod.rs    # Parser implementation
│   ├── renderer/     # AST → HTML
│   │   └── html.rs   # HTML renderer
│   ├── editor/       # WYSIWYG editing core
│   │   ├── document.rs   # Editable document
│   │   ├── commands.rs   # Undo/redo commands
│   │   ├── cursor.rs     # Cursor management
│   │   └── selection.rs  # Selection handling
│   ├── fs/           # File system operations
│   ├── themes/       # Theme management
│   └── export/       # Export to various formats
```

## Usage

### Basic Parsing and Rendering

```rust
use typora_rust::parser::parse_markdown;
use typora_rust::renderer::render_to_html;

fn main() {
    let markdown = "# Hello\n\nWorld";
    let document = parse_markdown(markdown).unwrap();
    let html = render_to_html(&document);
    println!("{}", html);
}
```

### Document Editing

```rust
use typora_rust::editor::EditableDocument;

#[tokio::main]
async fn main() {
    // Create from Markdown
    let mut doc = EditableDocument::from_markdown("# Title").unwrap();

    // Convert back to Markdown
    let markdown = doc.to_markdown();

    // Save to file
    doc.save_as(std::path::Path::new("output.md")).await.unwrap();
}
```

### Export

```rust
use typora_rust::export::{ExportConfig, ExportFormat, export_to_string};

let config = ExportConfig::new(ExportFormat::Html);
let html = export_to_string(&document, &config).unwrap();
```

## Development

### Build

```bash
cargo build
```

### Test

```bash
cargo test
```

### Run Example

```bash
cargo run --example basic_usage
```

### Run the GUI Editor

```bash
cargo run
```

The GUI provides:
- **Edit Mode**: Pure markdown editing
- **Preview Mode**: Rendered document view
- **Split Mode**: Side-by-side editor and preview
- **Toolbar**: Formatting buttons (bold, italic, headings, lists, code blocks, links)
- **File Operations**: Open, Save, Save As

## Roadmap

- [x] Markdown AST design
- [x] Parser (pulldown-cmark integration)
- [x] HTML Renderer
- [x] Editor core (document, cursor, selection)
- [x] Theme system
- [x] File operations
- [x] Export functionality
- [x] GUI frontend (egui)
- [ ] Real-time collaboration
- [ ] Plugin system

## License

MIT

## Credits

- [pulldown-cmark](https://github.com/pulldown-cmark/pulldown-cmark) - Markdown parser
- Inspired by [Typora](https://typora.io/)
