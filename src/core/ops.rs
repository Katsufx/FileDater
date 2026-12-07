use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

use crate::core::history::{ActionKind, HistoryEntry};
use crate::i18n::Language;

pub struct MoveOutcome {
    pub final_path: PathBuf,
}

/// Déplace un fichier dans `dest_dir`, avec renommage automatique en cas de collision.
pub fn move_to_destination(
    file: &Path,
    dest_dir: &Path,
    lang: Language,
) -> Result<MoveOutcome, String> {
    if !file.is_file() {
        return Err(lang
            .pick(
                "le fichier n'existe plus",
                "the file no longer exists",
                "el archivo ya no existe",
            )
            .to_string());
    }
    if !dest_dir.is_dir() {
        return Err(lang
            .pick(
                "le dossier destination n'existe plus",
                "the destination folder no longer exists",
                "la carpeta de destino ya no existe",
            )
            .to_string());
    }

    let name = file.file_name().ok_or_else(|| {
        lang.pick(
            "nom de fichier invalide",
            "invalid file name",
            "nombre de archivo no válido",
        )
        .to_string()
    })?;
    let target = unique_destination(dest_dir, name);
    move_file(file, &target, lang)?;

    Ok(MoveOutcome { final_path: target })
}

/// Renvoie un chemin libre dans `dir` en conservant autant que possible le nom d'origine.
pub fn unique_destination(dir: &Path, name: &OsStr) -> PathBuf {
    let candidate = dir.join(name);
    if !candidate.exists() {
        return candidate;
    }

    let original = Path::new(name);
    let stem = original
        .file_stem()
        .map(|stem| stem.to_string_lossy().to_string())
        .unwrap_or_else(|| "fichier".to_string());
    let extension = original
        .extension()
        .map(|ext| ext.to_string_lossy().to_string());

    for index in 1..10_000 {
        let file_name = match &extension {
            Some(ext) => format!("{stem} ({index}).{ext}"),
            None => format!("{stem} ({index})"),
        };
        let attempt = dir.join(file_name);
        if !attempt.exists() {
            return attempt;
        }
    }

    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or(0);
    dir.join(format!("{stem}-{stamp}"))
}

/// Déplacement robuste : `rename` puis, si nécessaire, copie vérifiée + suppression.
pub fn move_file(from: &Path, to: &Path, lang: Language) -> Result<(), String> {
    if let Some(parent) = to.parent() {
        fs::create_dir_all(parent).map_err(|error| {
            format!(
                "{} : {error}",
                lang.pick(
                    "création du dossier impossible",
                    "could not create the folder",
                    "no se pudo crear la carpeta",
                )
            )
        })?;
    }

    match fs::rename(from, to) {
        Ok(()) => Ok(()),
        Err(rename_error) => copy_then_remove(from, to, lang).map_err(|error| {
            format!(
                "{} ({rename_error}) : {error}",
                lang.pick(
                    "déplacement impossible",
                    "could not move the file",
                    "no se pudo mover el archivo",
                )
            )
        }),
    }
}

fn copy_then_remove(from: &Path, to: &Path, lang: Language) -> Result<(), String> {
    let source_len = fs::metadata(from)
        .map_err(|error| {
            format!(
                "{} : {error}",
                lang.pick(
                    "lecture de la source impossible",
                    "could not read the source",
                    "no se pudo leer el origen",
                )
            )
        })?
        .len();

    fs::copy(from, to).map_err(|error| {
        format!(
            "{} : {error}",
            lang.pick("copie impossible", "copy failed", "no se pudo copiar",)
        )
    })?;

    let copied_len = fs::metadata(to)
        .map_err(|error| {
            format!(
                "{} : {error}",
                lang.pick(
                    "vérification de la copie impossible",
                    "could not verify the copy",
                    "no se pudo verificar la copia",
                )
            )
        })?
        .len();

    if copied_len != source_len {
        let _ = fs::remove_file(to);
        return Err(lang
            .pick(
                "copie incomplète, opération annulée",
                "incomplete copy, operation cancelled",
                "copia incompleta, operación cancelada",
            )
            .to_string());
    }

    fs::remove_file(from).map_err(|error| {
        let _ = fs::remove_file(to);
        format!(
            "{} : {error}",
            lang.pick(
                "suppression de la source impossible",
                "could not remove the source",
                "no se pudo eliminar el origen",
            )
        )
    })
}

/// Envoie un fichier à la corbeille système (Windows ou XDG).
pub fn to_trash(path: &Path, lang: Language) -> Result<(), String> {
    if !path.exists() {
        return Err(lang
            .pick(
                "le fichier n'existe plus",
                "the file no longer exists",
                "el archivo ya no existe",
            )
            .to_string());
    }

    trash::delete(path).map_err(|error| {
        format!(
            "{} : {error}",
            lang.pick(
                "corbeille impossible",
                "could not move to the trash",
                "no se pudo mover a la papelera",
            )
        )
    })
}

/// Vérifie qu'un nom de dossier est acceptable sous Windows.
pub fn validate_folder_name(name: &str, lang: Language) -> Result<String, String> {
    let name = name.trim();

    if name.is_empty() {
        return Err(lang
            .pick(
                "le nom ne peut pas être vide",
                "the name cannot be empty",
                "el nombre no puede estar vacío",
            )
            .to_string());
    }
    if name == "." || name == ".." {
        return Err(lang
            .pick(
                "ce nom est réservé",
                "this name is reserved",
                "este nombre está reservado",
            )
            .to_string());
    }
    if name.chars().any(|c| c.is_control()) {
        return Err(lang
            .pick(
                "le nom contient des caractères invisibles",
                "the name contains invisible characters",
                "el nombre contiene caracteres invisibles",
            )
            .to_string());
    }
    if let Some(bad) = name
        .chars()
        .find(|c| matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*'))
    {
        let pattern = lang.pick(
            "le caractère « {} » est interdit dans un nom de dossier",
            "the character \"{}\" is not allowed in a folder name",
            "el carácter «{}» no está permitido en un nombre de carpeta",
        );
        return Err(pattern.replace("{}", &bad.to_string()));
    }
    if name.ends_with('.') || name.ends_with(' ') {
        return Err(lang
            .pick(
                "le nom ne peut pas se terminer par un point ou un espace",
                "the name cannot end with a dot or a space",
                "el nombre no puede terminar con un punto ni un espacio",
            )
            .to_string());
    }

    let stem = name.split('.').next().unwrap_or(name).to_ascii_uppercase();
    const RESERVED: [&str; 22] = [
        "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
        "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
    ];
    if RESERVED.contains(&stem.as_str()) {
        return Err(lang
            .pick(
                "ce nom est réservé par Windows",
                "this name is reserved by Windows",
                "este nombre está reservado por Windows",
            )
            .to_string());
    }

    Ok(name.to_string())
}

/// Crée un dossier dans `parent` et renvoie son chemin.
pub fn create_folder(parent: &Path, name: &str, lang: Language) -> Result<PathBuf, String> {
    let name = validate_folder_name(name, lang)?;

    if !parent.is_dir() {
        return Err(lang
            .pick(
                "le dossier parent n'existe plus",
                "the parent folder no longer exists",
                "la carpeta principal ya no existe",
            )
            .to_string());
    }

    let target = parent.join(&name);
    if target.exists() {
        let pattern = lang.pick(
            "« {} » existe déjà à cet endroit",
            "\"{}\" already exists here",
            "«{}» ya existe en esta ubicación",
        );
        return Err(pattern.replace("{}", &name));
    }

    fs::create_dir(&target).map_err(|error| {
        format!(
            "{} : {error}",
            lang.pick(
                "création du dossier impossible",
                "could not create the folder",
                "no se pudo crear la carpeta",
            )
        )
    })?;

    Ok(target)
}

/// Annule une entrée d'historique et renvoie le chemin restauré du fichier.
pub fn undo(entry: &HistoryEntry, lang: Language) -> Result<PathBuf, String> {
    match &entry.kind {
        ActionKind::Kept => Ok(entry.before.clone()),
        ActionKind::Moved { .. } => {
            if !entry.after.is_file() {
                let pattern = lang.pick(
                    "fichier introuvable : {}",
                    "file not found: {}",
                    "archivo no encontrado: {}",
                );
                return Err(pattern.replace("{}", &entry.after.display().to_string()));
            }

            let parent = entry.before.parent().ok_or_else(|| {
                lang.pick(
                    "dossier d'origine introuvable",
                    "source folder not found",
                    "carpeta de origen no encontrada",
                )
                .to_string()
            })?;
            let name = entry.before.file_name().ok_or_else(|| {
                lang.pick(
                    "nom d'origine introuvable",
                    "original name not found",
                    "nombre original no encontrado",
                )
                .to_string()
            })?;

            let target = unique_destination(parent, name);
            move_file(&entry.after, &target, lang)?;
            Ok(target)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsStr;

    const LANG: Language = Language::Fr;

    fn temp_dir(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("filedater-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn collision_gets_a_suffix() {
        let dir = temp_dir("collision");
        fs::write(dir.join("a.txt"), b"one").unwrap();

        let candidate = unique_destination(&dir, OsStr::new("a.txt"));
        assert_eq!(candidate, dir.join("a (1).txt"));
    }

    #[test]
    fn move_then_undo_restores_the_file() {
        let root = temp_dir("move-undo");
        let source = root.join("source");
        let target = root.join("target");
        fs::create_dir_all(&source).unwrap();
        fs::create_dir_all(&target).unwrap();

        let file = source.join("photo.jpg");
        fs::write(&file, b"data").unwrap();

        let outcome = move_to_destination(&file, &target, LANG).unwrap();
        assert!(!file.exists());
        assert!(outcome.final_path.exists());

        let entry = HistoryEntry::moved(file.clone(), outcome.final_path, target.clone());
        let restored = undo(&entry, LANG).unwrap();

        assert_eq!(restored, file);
        assert_eq!(fs::read(&file).unwrap(), b"data");
    }

    #[test]
    fn undo_uses_a_suffix_if_the_name_is_taken_again() {
        let root = temp_dir("undo-collision");
        let source = root.join("source");
        let target = root.join("target");
        fs::create_dir_all(&source).unwrap();
        fs::create_dir_all(&target).unwrap();

        let file = source.join("notes.txt");
        fs::write(&file, b"old").unwrap();

        let outcome = move_to_destination(&file, &target, LANG).unwrap();
        fs::write(&file, b"new").unwrap();

        let entry = HistoryEntry::moved(file.clone(), outcome.final_path, target);
        let restored = undo(&entry, LANG).unwrap();

        assert_ne!(restored, file);
        assert_eq!(fs::read(&file).unwrap(), b"new");
        assert_eq!(fs::read(&restored).unwrap(), b"old");
    }

    #[test]
    fn move_renames_when_an_identical_file_already_exists() {
        let root = temp_dir("identical-collision");
        let source = root.join("source");
        let target = root.join("target");
        fs::create_dir_all(&source).unwrap();
        fs::create_dir_all(&target).unwrap();

        let file = source.join("meme-fichier.bin");
        fs::write(&file, b"identique").unwrap();
        let existing = target.join("meme-fichier.bin");
        fs::write(&existing, b"identique").unwrap();

        let outcome = move_to_destination(&file, &target, LANG).unwrap();

        assert!(!file.exists());
        assert_eq!(outcome.final_path, target.join("meme-fichier (1).bin"));
        assert_eq!(fs::read(&existing).unwrap(), b"identique");
        assert_eq!(fs::read(&outcome.final_path).unwrap(), b"identique");
    }

    #[test]
    fn move_renames_again_for_a_second_collision() {
        let root = temp_dir("identical-collision-2");
        let source = root.join("source");
        let target = root.join("target");
        fs::create_dir_all(&source).unwrap();
        fs::create_dir_all(&target).unwrap();

        let file = source.join("meme-fichier.bin");
        fs::write(&file, b"identique").unwrap();
        fs::write(target.join("meme-fichier.bin"), b"identique").unwrap();
        fs::write(target.join("meme-fichier (1).bin"), b"identique").unwrap();

        let outcome = move_to_destination(&file, &target, LANG).unwrap();

        assert_eq!(outcome.final_path, target.join("meme-fichier (2).bin"));
        assert_eq!(
            fs::read(target.join("meme-fichier.bin")).unwrap(),
            b"identique"
        );
        assert_eq!(
            fs::read(target.join("meme-fichier (1).bin")).unwrap(),
            b"identique"
        );
        assert_eq!(fs::read(&outcome.final_path).unwrap(), b"identique");
    }

    #[test]
    fn undo_after_an_identical_collision_keeps_both_files() {
        let root = temp_dir("identical-collision-undo");
        let source = root.join("source");
        let target = root.join("target");
        fs::create_dir_all(&source).unwrap();
        fs::create_dir_all(&target).unwrap();

        let file = source.join("meme-fichier.bin");
        fs::write(&file, b"identique").unwrap();
        fs::write(target.join("meme-fichier.bin"), b"identique").unwrap();

        let outcome = move_to_destination(&file, &target, LANG).unwrap();
        let entry = HistoryEntry::moved(file.clone(), outcome.final_path.clone(), target.clone());
        let restored = undo(&entry, LANG).unwrap();

        assert_eq!(restored, file);
        assert_eq!(fs::read(&restored).unwrap(), b"identique");
        assert_eq!(
            fs::read(target.join("meme-fichier.bin")).unwrap(),
            b"identique"
        );
        assert!(!outcome.final_path.exists());
    }

    #[test]
    fn folder_names_are_validated() {
        assert!(validate_folder_name("Photos 2026", LANG).is_ok());
        assert!(validate_folder_name("", LANG).is_err());
        assert!(validate_folder_name("a/b", LANG).is_err());
        assert!(validate_folder_name("CON", LANG).is_err());
        assert!(validate_folder_name("nom.", LANG).is_err());
        assert!(validate_folder_name("..", LANG).is_err());
    }

    #[test]
    fn create_folder_refuses_existing_names() {
        let root = temp_dir("create-folder");

        let created = create_folder(&root, "Archives", LANG).unwrap();
        assert!(created.is_dir());

        assert!(create_folder(&root, "Archives", LANG).is_err());
        assert!(create_folder(&root, "bad:name", LANG).is_err());
    }
}
