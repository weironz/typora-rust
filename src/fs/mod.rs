//! File system operations module
//!
//! Provides file watching, directory traversal, and file I/O operations.

use anyhow::{Context, Result};
use std::path::{Path, PathBuf};
use tokio::fs;

/// Information about a file or directory
#[derive(Debug, Clone)]
pub struct FileInfo {
    pub path: PathBuf,
    pub name: String,
    pub is_directory: bool,
    pub size: u64,
    pub modified: Option<std::time::SystemTime>,
}

/// File system manager
pub struct FileManager {
    current_dir: PathBuf,
}

impl FileManager {
    /// Create a new file manager starting at the given directory
    pub async fn new(initial_dir: Option<PathBuf>) -> Result<Self> {
        let current_dir = match initial_dir {
            Some(dir) => dir,
            None => std::env::current_dir().context("Failed to get current directory")?,
        };

        Ok(Self { current_dir })
    }

    /// Get current directory
    pub fn current_dir(&self) -> &Path {
        &self.current_dir
    }

    /// Change current directory
    pub async fn change_dir(&mut self, path: &Path) -> Result<()> {
        let canonical = tokio::fs::canonicalize(path).await
            .with_context(|| format!("Failed to resolve path: {}", path.display()))?;

        if !canonical.is_dir() {
            anyhow::bail!("Path is not a directory: {}", canonical.display());
        }

        self.current_dir = canonical;
        Ok(())
    }

    /// List files in current directory
    pub async fn list_files(&self) -> Result<Vec<FileInfo>> {
        self.list_directory(&self.current_dir).await
    }

    /// List files in a specific directory
    pub async fn list_directory(&self, path: &Path) -> Result<Vec<FileInfo>> {
        let mut entries = fs::read_dir(path)
            .await
            .with_context(|| format!("Failed to read directory: {}", path.display()))?;

        let mut files = Vec::new();

        while let Some(entry) = entries.next_entry().await? {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();

            // Skip hidden files on Unix
            #[cfg(unix)]
            if name.starts_with('.') {
                continue;
            }

            let metadata = match entry.metadata().await {
                Ok(m) => m,
                Err(_) => continue, // Skip files we can't read
            };

            files.push(FileInfo {
                is_directory: metadata.is_dir(),
                size: metadata.len(),
                modified: metadata.modified().ok(),
                name,
                path,
            });
        }

        // Sort: directories first, then files alphabetically
        files.sort_by(|a, b| {
            match (a.is_directory, b.is_directory) {
                (true, false) => std::cmp::Ordering::Less,
                (false, true) => std::cmp::Ordering::Greater,
                _ => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
            }
        });

        Ok(files)
    }

    /// Get file info for a specific path
    pub async fn get_file_info(&self, path: &Path) -> Result<FileInfo> {
        let metadata = fs::metadata(path)
            .await
            .with_context(|| format!("Failed to get metadata for: {}", path.display()))?;

        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();

        Ok(FileInfo {
            path: path.to_path_buf(),
            name,
            is_directory: metadata.is_dir(),
            size: metadata.len(),
            modified: metadata.modified().ok(),
        })
    }

    /// Check if a file is a Markdown file
    pub fn is_markdown_file(path: &Path) -> bool {
        match path.extension() {
            Some(ext) => {
                let ext = ext.to_string_lossy().to_lowercase();
                ext == "md" || ext == "markdown" || ext == "mdown" || ext == "mkd"
            }
            None => false,
        }
    }

    /// Get parent directory
    pub fn get_parent(&self, path: &Path) -> Option<PathBuf> {
        path.parent().map(|p| p.to_path_buf())
    }

    /// Create directory
    pub async fn create_directory(&self, path: &Path) -> Result<()> {
        fs::create_dir_all(path)
            .await
            .with_context(|| format!("Failed to create directory: {}", path.display()))?;
        Ok(())
    }

    /// Delete file or directory
    pub async fn delete(&self, path: &Path) -> Result<()> {
        let metadata = fs::metadata(path).await?;

        if metadata.is_dir() {
            fs::remove_dir_all(path)
                .await
                .with_context(|| format!("Failed to delete directory: {}", path.display()))?;
        } else {
            fs::remove_file(path)
                .await
                .with_context(|| format!("Failed to delete file: {}", path.display()))?;
        }

        Ok(())
    }

    /// Rename file or directory
    pub async fn rename(&self, from: &Path, to: &Path) -> Result<()> {
        fs::rename(from, to)
            .await
            .with_context(|| {
                format!("Failed to rename {} to {}", from.display(), to.display())
            })?;
        Ok(())
    }
}

/// File watcher for monitoring file changes
pub struct FileWatcher {
    _watcher: notify::RecommendedWatcher,
}

impl FileWatcher {
    /// Create a new file watcher
    pub fn new<F>(callback: F) -> Result<Self>
    where
        F: Fn(notify::Event) + Send + 'static,
    {
        use notify::{Config, Event, RecommendedWatcher, RecursiveMode, Watcher};

        let watcher = RecommendedWatcher::new(
            move |res: Result<Event, notify::Error>| {
                if let Ok(event) = res {
                    callback(event);
                }
            },
            Config::default(),
        )?;

        Ok(Self { _watcher: watcher })
    }

    /// Watch a directory for changes
    pub fn watch(&mut self, path: &Path) -> Result<()> {
        use notify::{RecursiveMode, Watcher};

        // Implementation would use self._watcher.watch()
        // For now, this is a placeholder
        Ok(())
    }
}

/// Recent files manager
#[derive(Debug, Clone)]
pub struct RecentFiles {
    files: Vec<PathBuf>,
    max_count: usize,
}

impl RecentFiles {
    pub fn new(max_count: usize) -> Self {
        Self {
            files: Vec::new(),
            max_count,
        }
    }

    /// Add a file to recent files
    pub fn add(&mut self, path: PathBuf) {
        // Remove if already exists
        self.files.retain(|p| p != &path);

        // Add to front
        self.files.insert(0, path);

        // Trim to max
        if self.files.len() > self.max_count {
            self.files.truncate(self.max_count);
        }
    }

    /// Get recent files list
    pub fn files(&self) -> &[PathBuf] {
        &self.files
    }

    /// Clear recent files
    pub fn clear(&mut self) {
        self.files.clear();
    }

    /// Remove a specific file
    pub fn remove(&mut self, path: &Path) {
        self.files.retain(|p| p != path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_markdown_file() {
        assert!(FileManager::is_markdown_file(Path::new("test.md")));
        assert!(FileManager::is_markdown_file(Path::new("test.markdown")));
        assert!(FileManager::is_markdown_file(Path::new("test.mdown")));
        assert!(!FileManager::is_markdown_file(Path::new("test.txt")));
        assert!(!FileManager::is_markdown_file(Path::new("test")));
    }

    #[test]
    fn test_recent_files() {
        let mut recent = RecentFiles::new(5);

        recent.add(PathBuf::from("/a/file1.md"));
        recent.add(PathBuf::from("/a/file2.md"));
        recent.add(PathBuf::from("/a/file1.md")); // Duplicate

        assert_eq!(recent.files().len(), 2);
        assert_eq!(recent.files()[0], PathBuf::from("/a/file1.md"));
    }
}
