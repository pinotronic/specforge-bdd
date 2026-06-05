use std::{
    fs,
    path::{Component, Path, PathBuf},
};

use anyhow::{Context, Result};

use crate::ports::export_service::{ExportManifest, ExportService, VirtualFile};

pub struct LocalExportService;

impl ExportService for LocalExportService {
    fn export(
        &self,
        base_dir: &Path,
        files: &[VirtualFile],
        overwrite: bool,
    ) -> Result<ExportManifest> {
        fs::create_dir_all(base_dir)
            .with_context(|| format!("Cannot create export directory: {}", base_dir.display()))?;

        let mut manifest = ExportManifest::default();

        for file in files {
            let dest = safe_join(base_dir, &file.relative_path)?;

            if dest.exists() && !overwrite {
                manifest.skipped.push(dest);
                continue;
            }

            if let Some(parent) = dest.parent() {
                fs::create_dir_all(parent)
                    .with_context(|| format!("Cannot create subdirectory: {}", parent.display()))?;
            }

            fs::write(&dest, &file.content)
                .with_context(|| format!("Cannot write file: {}", dest.display()))?;

            manifest.written.push(dest);
        }

        Ok(manifest)
    }
}

fn safe_join(base: &Path, relative: &Path) -> Result<PathBuf> {
    for component in relative.components() {
        if component == Component::ParentDir {
            anyhow::bail!(
                "Path traversal not allowed in export path: {}",
                relative.display()
            );
        }
    }
    Ok(base.join(relative))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::export_service::VirtualFile;
    use std::path::PathBuf;
    use uuid::Uuid;

    struct TempDir(PathBuf);

    impl TempDir {
        fn new() -> Self {
            let dir = std::env::temp_dir().join(format!("specforge_test_{}", Uuid::new_v4()));
            fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn writes_virtual_files_to_disk() {
        let dir = TempDir::new();
        let service = LocalExportService;

        let files = vec![
            VirtualFile::new("README.md", "# Proyecto"),
            VirtualFile::new("ESPECIFICACION_REQUISITOS.md", "# Requisitos"),
        ];

        let manifest = service.export(dir.path(), &files, false).unwrap();

        assert_eq!(manifest.written.len(), 2);
        assert!(manifest.skipped.is_empty());
        assert!(dir.path().join("README.md").exists());
        assert!(dir.path().join("ESPECIFICACION_REQUISITOS.md").exists());
    }

    #[test]
    fn creates_subdirectories_for_feature_files() {
        let dir = TempDir::new();
        let service = LocalExportService;

        let files = vec![VirtualFile::new(
            PathBuf::from("features").join("registro.feature"),
            "# language: es\n\nCaracterística: Registro\n",
        )];

        let manifest = service.export(dir.path(), &files, false).unwrap();

        assert_eq!(manifest.written.len(), 1);
        assert!(
            dir.path()
                .join("features")
                .join("registro.feature")
                .exists()
        );
    }

    #[test]
    fn skips_existing_files_when_overwrite_is_false() {
        let dir = TempDir::new();
        let service = LocalExportService;

        let files = vec![VirtualFile::new("README.md", "original")];
        service.export(dir.path(), &files, false).unwrap();

        let files2 = vec![VirtualFile::new("README.md", "updated")];
        let manifest = service.export(dir.path(), &files2, false).unwrap();

        assert_eq!(manifest.written.len(), 0);
        assert_eq!(manifest.skipped.len(), 1);

        let content = fs::read_to_string(dir.path().join("README.md")).unwrap();
        assert_eq!(content, "original");
    }

    #[test]
    fn overwrites_existing_files_when_flag_is_true() {
        let dir = TempDir::new();
        let service = LocalExportService;

        service
            .export(dir.path(), &[VirtualFile::new("f.md", "v1")], false)
            .unwrap();
        service
            .export(dir.path(), &[VirtualFile::new("f.md", "v2")], true)
            .unwrap();

        let content = fs::read_to_string(dir.path().join("f.md")).unwrap();
        assert_eq!(content, "v2");
    }

    #[test]
    fn rejects_path_traversal_attempt() {
        let dir = TempDir::new();
        let service = LocalExportService;

        let files = vec![VirtualFile::new(
            PathBuf::from("..").join("evil.txt"),
            "pwned",
        )];

        let result = service.export(dir.path(), &files, false);
        assert!(result.is_err());
    }

    #[test]
    fn written_files_have_correct_content() {
        let dir = TempDir::new();
        let service = LocalExportService;

        let content = "# Plan TDD\n\n## Funcionalidad: Alta de producto\n";
        let files = vec![VirtualFile::new("PLAN_TDD.md", content)];
        service.export(dir.path(), &files, false).unwrap();

        let read_back = fs::read_to_string(dir.path().join("PLAN_TDD.md")).unwrap();
        assert_eq!(read_back, content);
    }
}
