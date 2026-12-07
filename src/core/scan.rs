use std::path::{Path, PathBuf};

use walkdir::WalkDir;

use crate::contract::ScanDepth;

/// Plafond du scan récursif : évite de figer l'interface et de saturer la
/// mémoire quand l'utilisateur choisit un dossier trop large (racine, home…).
pub const MAX_SCAN_FILES: usize = 50_000;

/// Liste les fichiers d'un dossier, selon la profondeur demandée.
/// Les sous-arbres de `excluded` (dossiers destinations) ne sont pas parcourus :
/// ils ne doivent pas compter dans le plafond.
pub fn scan_folder(root: &Path, depth: ScanDepth, excluded: &[PathBuf]) -> Vec<PathBuf> {
    scan_folder_capped(root, depth, excluded, MAX_SCAN_FILES)
}

fn scan_folder_capped(
    root: &Path,
    depth: ScanDepth,
    excluded: &[PathBuf],
    max: usize,
) -> Vec<PathBuf> {
    let max_depth = match depth {
        ScanDepth::Direct => 1,
        ScanDepth::Recursive => usize::MAX,
    };

    WalkDir::new(root)
        .max_depth(max_depth)
        .follow_links(false)
        .into_iter()
        // La racine est choisie explicitement : on ne la filtre jamais, même si
        // son nom commence par un point ou porte l'attribut caché de Windows.
        .filter_entry(|entry| {
            entry.depth() == 0
                || (!is_hidden(entry.path())
                    && !excluded.iter().any(|skip| entry.path().starts_with(skip)))
        })
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_type().is_file())
        .map(|entry| entry.into_path())
        // +1 pour que l'appelant distingue « exactement le plafond » de « dépassé ».
        .take(max + 1)
        .collect()
}

/// Nombre de fichiers directement dans un dossier (non récursif).
pub fn count_files(dir: &Path) -> usize {
    std::fs::read_dir(dir)
        .map(|entries| {
            entries
                .filter_map(|entry| entry.ok())
                .filter(|entry| entry.file_type().map(|t| t.is_file()).unwrap_or(false))
                .count()
        })
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hidden_root_is_still_scanned() {
        let root = std::env::temp_dir().join(format!(".filedater-scan-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("a.txt"), b"x").unwrap();

        let files = scan_folder(&root, ScanDepth::Direct, &[]);
        assert_eq!(files.len(), 1);

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn destination_subtrees_do_not_count_toward_the_cap() {
        let root = std::env::temp_dir().join(format!(".filedater-scan-cap-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("skip")).unwrap();
        for name in ["a.txt", "b.txt", "c.txt"] {
            std::fs::write(root.join(name), b"x").unwrap();
        }
        for name in ["d.txt", "e.txt", "f.txt"] {
            std::fs::write(root.join("skip").join(name), b"x").unwrap();
        }

        let excluded = [root.join("skip")];
        let files = scan_folder_capped(&root, ScanDepth::Recursive, &excluded, 3);
        assert_eq!(files.len(), 3);

        let files = scan_folder_capped(&root, ScanDepth::Recursive, &excluded, 2);
        assert_eq!(files.len(), 3); // 2 acceptés + 1 sentinelle

        let _ = std::fs::remove_dir_all(&root);
    }
}

fn is_hidden(path: &Path) -> bool {
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_default();

    if name.starts_with('.') {
        return true;
    }

    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;

        const FILE_ATTRIBUTE_HIDDEN: u32 = 0x2;
        const FILE_ATTRIBUTE_SYSTEM: u32 = 0x4;

        if let Ok(metadata) = std::fs::metadata(path) {
            let attributes = metadata.file_attributes();
            if attributes & (FILE_ATTRIBUTE_HIDDEN | FILE_ATTRIBUTE_SYSTEM) != 0 {
                return true;
            }
        }
    }

    false
}
