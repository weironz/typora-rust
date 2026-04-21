//! Theme system for the editor
//!
//! Manages CSS themes, syntax highlighting, and appearance settings.

use anyhow::{Context, Result};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Theme configuration
#[derive(Debug, Clone)]
pub struct Theme {
    pub name: String,
    pub display_name: String,
    pub is_dark: bool,
    pub css_content: String,
    pub colors: ThemeColors,
}

/// Color palette for a theme
#[derive(Debug, Clone)]
pub struct ThemeColors {
    pub background: String,
    pub foreground: String,
    pub accent: String,
    pub selection: String,
    pub cursor: String,
    pub line_highlight: String,
    pub comment: String,
    pub keyword: String,
    pub string: String,
    pub number: String,
    pub heading: String,
    pub link: String,
}

impl Default for ThemeColors {
    fn default() -> Self {
        Self {
            background: "#ffffff".to_string(),
            foreground: "#333333".to_string(),
            accent: "#2f6f9f".to_string(),
            selection: "#b3d7ff".to_string(),
            cursor: "#333333".to_string(),
            line_highlight: "#f5f5f5".to_string(),
            comment: "#999988".to_string(),
            keyword: "#000000".to_string(),
            string: "#d01040".to_string(),
            number: "#009999".to_string(),
            heading: "#2f6f9f".to_string(),
            link: "#2f6f9f".to_string(),
        }
    }
}

impl Theme {
    /// Create a new theme with default colors
    pub fn new(name: impl Into<String>, display_name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            display_name: display_name.into(),
            is_dark: false,
            css_content: String::new(),
            colors: ThemeColors::default(),
        }
    }

    /// Create the default light theme
    pub fn default_light() -> Self {
        Self {
            name: "light".to_string(),
            display_name: "Light".to_string(),
            is_dark: false,
            css_content: DEFAULT_LIGHT_CSS.to_string(),
            colors: ThemeColors::default(),
        }
    }

    /// Create the default dark theme
    pub fn default_dark() -> Self {
        Self {
            name: "dark".to_string(),
            display_name: "Dark".to_string(),
            is_dark: true,
            css_content: DEFAULT_DARK_CSS.to_string(),
            colors: ThemeColors {
                background: "#1e1e1e".to_string(),
                foreground: "#d4d4d4".to_string(),
                accent: "#569cd6".to_string(),
                selection: "#264f78".to_string(),
                cursor: "#d4d4d4".to_string(),
                line_highlight: "#2a2d2e".to_string(),
                comment: "#6a9955".to_string(),
                keyword: "#569cd6".to_string(),
                string: "#ce9178".to_string(),
                number: "#b5cea8".to_string(),
                heading: "#569cd6".to_string(),
                link: "#4fc1ff".to_string(),
            },
        }
    }

    /// Generate CSS for syntax highlighting
    pub fn generate_syntax_css(&self) -> String {
        format!(
            r#"
            .syntax-comment {{ color: {}; }}
            .syntax-keyword {{ color: {}; font-weight: bold; }}
            .syntax-string {{ color: {}; }}
            .syntax-number {{ color: {}; }}
            .syntax-function {{ color: {}; }}
            .syntax-type {{ color: {}; }}
            "#,
            self.colors.comment,
            self.colors.keyword,
            self.colors.string,
            self.colors.number,
            self.colors.accent,
            self.colors.heading,
        )
    }

    /// Generate CSS variables
    pub fn generate_css_variables(&self) -> String {
        format!(
            r#"
            :root {{
                --bg-color: {};
                --fg-color: {};
                --accent-color: {};
                --selection-color: {};
                --cursor-color: {};
                --line-highlight: {};
                --link-color: {};
            }}
            "#,
            self.colors.background,
            self.colors.foreground,
            self.colors.accent,
            self.colors.selection,
            self.colors.cursor,
            self.colors.line_highlight,
            self.colors.link,
        )
    }
}

/// Theme manager
pub struct ThemeManager {
    themes: HashMap<String, Theme>,
    current_theme: String,
    custom_themes_dir: Option<PathBuf>,
}

impl ThemeManager {
    /// Create a new theme manager with default themes
    pub fn new() -> Self {
        let mut themes = HashMap::new();

        let light = Theme::default_light();
        let dark = Theme::default_dark();

        themes.insert(light.name.clone(), light);
        themes.insert(dark.name.clone(), dark);

        Self {
            themes,
            current_theme: "light".to_string(),
            custom_themes_dir: None,
        }
    }

    /// Set directory for custom themes
    pub fn set_custom_themes_dir(&mut self, dir: PathBuf) {
        self.custom_themes_dir = Some(dir);
    }

    /// Get all available themes
    pub fn available_themes(&self) -> Vec<&Theme> {
        self.themes.values().collect()
    }

    /// Get current theme
    pub fn current_theme(&self) -> Option<&Theme> {
        self.themes.get(&self.current_theme)
    }

    /// Set current theme by name
    pub fn set_theme(&mut self, name: &str) -> Result<()> {
        if self.themes.contains_key(name) {
            self.current_theme = name.to_string();
            Ok(())
        } else {
            anyhow::bail!("Theme '{}' not found", name)
        }
    }

    /// Add a custom theme
    pub fn add_theme(&mut self, theme: Theme) {
        self.themes.insert(theme.name.clone(), theme);
    }

    /// Load theme from CSS file
    pub async fn load_theme_from_file(&mut self, path: &Path) -> Result<()> {
        let content = tokio::fs::read_to_string(path)
            .await
            .with_context(|| format!("Failed to read theme file: {}", path.display()))?;

        let name = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("custom")
            .to_string();

        let display_name = name.clone();

        let theme = Theme {
            name,
            display_name,
            is_dark: content.contains("dark"),
            css_content: content,
            colors: ThemeColors::default(),
        };

        self.add_theme(theme);
        Ok(())
    }

    /// Get CSS for current theme
    pub fn get_current_css(&self) -> String {
        if let Some(theme) = self.current_theme() {
            format!(
                "{}\n{}\n{}",
                theme.generate_css_variables(),
                theme.css_content,
                theme.generate_syntax_css()
            )
        } else {
            String::new()
        }
    }

    /// Toggle between light and dark themes
    pub fn toggle_dark_mode(&mut self) {
        if self.current_theme == "light" {
            let _ = self.set_theme("dark");
        } else {
            let _ = self.set_theme("light");
        }
    }
}

impl Default for ThemeManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Default light theme CSS
const DEFAULT_LIGHT_CSS: &str = r#"
body {
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, "Helvetica Neue", Arial, sans-serif;
    font-size: 16px;
    line-height: 1.6;
    color: var(--fg-color);
    background-color: var(--bg-color);
    max-width: 900px;
    margin: 0 auto;
    padding: 20px;
}

h1, h2, h3, h4, h5, h6 {
    color: var(--heading-color);
    font-weight: 600;
    line-height: 1.25;
    margin-top: 24px;
    margin-bottom: 16px;
}

h1 { font-size: 2em; border-bottom: 1px solid #eaecef; padding-bottom: 0.3em; }
h2 { font-size: 1.5em; border-bottom: 1px solid #eaecef; padding-bottom: 0.3em; }
h3 { font-size: 1.25em; }
h4 { font-size: 1em; }
h5 { font-size: 0.875em; }
h6 { font-size: 0.85em; color: #6a737d; }

p {
    margin-top: 0;
    margin-bottom: 16px;
}

a {
    color: var(--link-color);
    text-decoration: none;
}

a:hover {
    text-decoration: underline;
}

pre {
    background-color: #f6f8fa;
    border-radius: 6px;
    font-size: 85%;
    line-height: 1.45;
    overflow: auto;
    padding: 16px;
}

code {
    background-color: rgba(27, 31, 35, 0.05);
    border-radius: 3px;
    font-size: 85%;
    margin: 0;
    padding: 0.2em 0.4em;
    font-family: "SFMono-Regular", Consolas, "Liberation Mono", Menlo, monospace;
}

pre > code {
    background-color: transparent;
    border: 0;
    display: inline;
    line-height: inherit;
    margin: 0;
    overflow: visible;
    padding: 0;
    word-wrap: normal;
}

blockquote {
    border-left: 0.25em solid #dfe2e5;
    color: #6a737d;
    padding: 0 1em;
    margin: 0 0 16px 0;
}

ul, ol {
    margin-top: 0;
    margin-bottom: 16px;
    padding-left: 2em;
}

li {
    margin: 0.25em 0;
}

table {
    border-collapse: collapse;
    border-spacing: 0;
    display: block;
    overflow: auto;
    width: 100%;
    margin-bottom: 16px;
}

table th, table td {
    border: 1px solid #dfe2e5;
    padding: 6px 13px;
}

table tr:nth-child(2n) {
    background-color: #f6f8fa;
}

table th {
    background-color: #f6f8fa;
    font-weight: 600;
}

img {
    max-width: 100%;
    box-sizing: content-box;
}

hr {
    background-color: #e1e4e8;
    border: 0;
    height: 0.25em;
    margin: 24px 0;
    padding: 0;
}
"#;

/// Default dark theme CSS
const DEFAULT_DARK_CSS: &str = r#"
body {
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, "Helvetica Neue", Arial, sans-serif;
    font-size: 16px;
    line-height: 1.6;
    color: var(--fg-color);
    background-color: var(--bg-color);
    max-width: 900px;
    margin: 0 auto;
    padding: 20px;
}

h1, h2, h3, h4, h5, h6 {
    color: var(--heading-color);
    font-weight: 600;
    line-height: 1.25;
    margin-top: 24px;
    margin-bottom: 16px;
}

h1 { font-size: 2em; border-bottom: 1px solid #30363d; padding-bottom: 0.3em; }
h2 { font-size: 1.5em; border-bottom: 1px solid #30363d; padding-bottom: 0.3em; }
h3 { font-size: 1.25em; }
h4 { font-size: 1em; }
h5 { font-size: 0.875em; }
h6 { font-size: 0.85em; color: #8b949e; }

p {
    margin-top: 0;
    margin-bottom: 16px;
}

a {
    color: var(--link-color);
    text-decoration: none;
}

a:hover {
    text-decoration: underline;
}

pre {
    background-color: #161b22;
    border-radius: 6px;
    font-size: 85%;
    line-height: 1.45;
    overflow: auto;
    padding: 16px;
}

code {
    background-color: rgba(110, 118, 129, 0.4);
    border-radius: 3px;
    font-size: 85%;
    margin: 0;
    padding: 0.2em 0.4em;
    font-family: "SFMono-Regular", Consolas, "Liberation Mono", Menlo, monospace;
}

pre > code {
    background-color: transparent;
    border: 0;
    display: inline;
    line-height: inherit;
    margin: 0;
    overflow: visible;
    padding: 0;
    word-wrap: normal;
}

blockquote {
    border-left: 0.25em solid #30363d;
    color: #8b949e;
    padding: 0 1em;
    margin: 0 0 16px 0;
}

ul, ol {
    margin-top: 0;
    margin-bottom: 16px;
    padding-left: 2em;
}

li {
    margin: 0.25em 0;
}

table {
    border-collapse: collapse;
    border-spacing: 0;
    display: block;
    overflow: auto;
    width: 100%;
    margin-bottom: 16px;
}

table th, table td {
    border: 1px solid #30363d;
    padding: 6px 13px;
}

table tr:nth-child(2n) {
    background-color: #161b22;
}

table th {
    background-color: #161b22;
    font-weight: 600;
}

img {
    max-width: 100%;
    box-sizing: content-box;
}

hr {
    background-color: #30363d;
    border: 0;
    height: 0.25em;
    margin: 24px 0;
    padding: 0;
}
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_theme_creation() {
        let light = Theme::default_light();
        assert_eq!(light.name, "light");
        assert!(!light.is_dark);

        let dark = Theme::default_dark();
        assert_eq!(dark.name, "dark");
        assert!(dark.is_dark);
    }

    #[test]
    fn test_theme_manager() {
        let mut manager = ThemeManager::new();
        assert_eq!(manager.available_themes().len(), 2);

        assert!(manager.set_theme("dark").is_ok());
        assert!(manager.current_theme().unwrap().is_dark);

        assert!(manager.set_theme("nonexistent").is_err());
    }

    #[test]
    fn test_toggle_dark_mode() {
        let mut manager = ThemeManager::new();
        assert_eq!(manager.current_theme, "light");

        manager.toggle_dark_mode();
        assert_eq!(manager.current_theme, "dark");

        manager.toggle_dark_mode();
        assert_eq!(manager.current_theme, "light");
    }
}
