use std::path::{Path, PathBuf};

use anyhow::Result;

#[derive(Debug)]
pub struct VirtualFile {
    pub relative_path: PathBuf,
    pub content: String,
}

impl VirtualFile {
    pub fn new(relative_path: impl Into<PathBuf>, content: impl Into<String>) -> Self {
        Self {
            relative_path: relative_path.into(),
            content: content.into(),
        }
    }
}

#[derive(Debug, Default)]
pub struct ExportManifest {
    pub written: Vec<PathBuf>,
    pub skipped: Vec<PathBuf>,
}

pub trait ExportService {
    fn export(
        &self,
        base_dir: &Path,
        files: &[VirtualFile],
        overwrite: bool,
    ) -> Result<ExportManifest>;
}
