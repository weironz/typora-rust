//! Basic usage example for typora-rust

use typora_rust::parser::parse_markdown;
use typora_rust::renderer::render_to_html;

fn main() {
    // Sample Markdown content
    let markdown = r#"# Hello, Typora-Rust!

This is a **WYSIWYG** Markdown editor built with *Rust*.

## Features

- Fast parsing with pulldown-cmark
- Clean AST representation
- HTML rendering
- Theme support

## Code Example

```rust
fn main() {
    println!("Hello, World!");
}
```

## Links

Visit [Rust](https://www.rust-lang.org) for more information.

## Table

| Name  | Type  |
| ----- | ----- |
| Rust  | Lang  |
| Cargo | Build |
"#;

    // Parse Markdown to AST
    let document = parse_markdown(markdown).expect("Failed to parse Markdown");

    println!("Parsed document with {} blocks", document.children.len());
    println!();

    // Render to HTML
    let html = render_to_html(&document);

    println!("=== Generated HTML ===");
    println!("{}", html);
}
