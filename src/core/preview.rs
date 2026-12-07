use std::collections::{HashMap, HashSet};
use std::io::{Read, Seek};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread;
#[cfg(not(windows))]
use std::time::{Duration, Instant};

use eframe::egui;

use crate::i18n::Language;

const TEXT_LIMIT: u64 = 2 * 1024 * 1024;
const OFFICE_TEXT_LIMIT: usize = 160_000;
const OFFICE_ENTRY_LIMIT: u64 = 4 * 1024 * 1024;
const OFFICE_ROWS_LIMIT: usize = 200;
const OFFICE_SLIDES_LIMIT: usize = 6;

/// Marqueur remplaçable par le libellé « Diapositive » dans la langue active.
const SLIDE_MARKER: &str = "\u{1}slide:";

pub enum PreviewData {
    Image {
        width: usize,
        height: usize,
        rgba: Vec<u8>,
    },
    Text {
        text: String,
        truncated: bool,
    },
    None,
}

/// Génère les aperçus dans un thread dédié et conserve les textures déjà créées.
pub struct PreviewService {
    jobs: Sender<PathBuf>,
    results: Receiver<(PathBuf, PreviewData)>,
    cache: HashMap<PathBuf, PreviewData>,
    textures: HashMap<PathBuf, egui::TextureHandle>,
    pending: HashSet<PathBuf>,
    lang: Language,
}

impl PreviewService {
    pub fn new(ctx: egui::Context) -> Self {
        let (job_tx, job_rx) = channel::<PathBuf>();
        let (result_tx, result_rx) = channel::<(PathBuf, PreviewData)>();

        thread::spawn(move || {
            while let Ok(path) = job_rx.recv() {
                let data = generate(&path);
                if result_tx.send((path, data)).is_err() {
                    break;
                }
                ctx.request_repaint();
            }
        });

        Self {
            jobs: job_tx,
            results: result_rx,
            cache: HashMap::new(),
            textures: HashMap::new(),
            pending: HashSet::new(),
            lang: Language::default(),
        }
    }

    /// Change la langue des libellés d'aperçu (diapositives).
    pub fn set_language(&mut self, lang: Language) {
        self.lang = lang;
    }

    pub fn request(&mut self, path: &Path) {
        if self.cache.contains_key(path) || self.pending.contains(path) {
            return;
        }
        if self.jobs.send(path.to_path_buf()).is_ok() {
            self.pending.insert(path.to_path_buf());
        }
    }

    pub fn poll(&mut self) {
        while let Ok((path, data)) = self.results.try_recv() {
            // Ignore les résultats d'un fichier entre-temps retiré par trim().
            if self.pending.remove(&path) {
                self.cache.insert(path, data);
            }
        }
    }

    pub fn texture(&mut self, ctx: &egui::Context, path: &Path) -> Option<egui::TextureHandle> {
        if let Some(texture) = self.textures.get(path) {
            return Some(texture.clone());
        }

        if let Some(PreviewData::Image {
            width,
            height,
            rgba,
        }) = self.cache.get(path)
        {
            let image = egui::ColorImage::from_rgba_unmultiplied([*width, *height], rgba);
            let texture = ctx.load_texture(
                format!("preview-{}", path.display()),
                image,
                egui::TextureOptions::LINEAR,
            );
            self.textures.insert(path.to_path_buf(), texture.clone());
            return Some(texture);
        }

        None
    }

    pub fn text(&self, path: &Path) -> Option<(String, bool)> {
        match self.cache.get(path) {
            Some(PreviewData::Text { text, truncated }) => Some((self.localize(text), *truncated)),
            _ => None,
        }
    }

    fn localize(&self, text: &str) -> String {
        if !text.contains(SLIDE_MARKER) {
            return text.to_string();
        }
        let label = self.lang.pick("Diapositive", "Slide", "Diapositiva");
        text.replace(SLIDE_MARKER, &format!("{label} "))
    }

    /// Libère la mémoire des aperçus qui ne servent plus.
    pub fn trim(&mut self, keep: &HashSet<PathBuf>) {
        self.cache.retain(|path, _| keep.contains(path));
        self.textures.retain(|path, _| keep.contains(path));
        self.pending.retain(|path| keep.contains(path));
    }

    pub fn has_pending(&self) -> bool {
        !self.pending.is_empty()
    }

    pub fn is_pending(&self, path: &Path) -> bool {
        self.pending.contains(path)
    }
}

fn generate(path: &Path) -> PreviewData {
    let extension = path
        .extension()
        .map(|ext| ext.to_string_lossy().to_lowercase())
        .unwrap_or_default();

    if crate::core::media::is_text_path(path) {
        if let Some(data) = read_text(path) {
            return data;
        }
    }

    if matches!(
        extension.as_str(),
        "png" | "jpg" | "jpeg" | "gif" | "bmp" | "webp" | "tif" | "tiff" | "ico"
    ) {
        if let Some(preview) = decode_image(path) {
            return preview;
        }
    }

    #[cfg(windows)]
    {
        if let Some((width, height, rgba)) = crate::core::shell_thumb::thumbnail(path, 900) {
            return PreviewData::Image {
                width,
                height,
                rgba,
            };
        }
    }

    // Sous Linux, il n'y a pas d'aperçu système : on extrait une image de la
    // vidéo avec FFmpeg, comme le fait l'Explorateur sous Windows.
    #[cfg(not(windows))]
    if crate::core::media::kind_of(path) == crate::contract::MediaKind::Video {
        if let Some(preview) = video_frame(path) {
            return preview;
        }
    }

    if let Some(preview) = office_preview(path) {
        return preview;
    }

    PreviewData::None
}

/// Extrait une image d'une vidéo avec FFmpeg (Linux et macOS).
#[cfg(not(windows))]
fn video_frame(path: &Path) -> Option<PreviewData> {
    use std::process::{Command, Stdio};

    const SIDE: usize = 900;
    // Un fichier local bloqué (montage réseau, disque en difficulté) ne doit pas
    // figer l'unique thread d'aperçu : on abandonne FFmpeg après ce délai.
    const DEADLINE: Duration = Duration::from_secs(5);
    let ffmpeg = crate::core::media::ffmpeg_path()?;
    let filter = format!(
        "scale={SIDE}:{SIDE}:force_original_aspect_ratio=decrease,\
         pad={SIDE}:{SIDE}:(ow-iw)/2:(oh-ih)/2:color=black"
    );

    let frame = |second: &str| -> Option<Vec<u8>> {
        let mut child = Command::new(&ffmpeg)
            // Limite réseau ; le watchdog ci-dessous couvre les fichiers locaux.
            .args(["-v", "error", "-rw_timeout", "5000000", "-ss", second, "-i"])
            .arg(path)
            .args([
                "-frames:v",
                "1",
                "-vf",
                &filter,
                "-f",
                "rawvideo",
                "-pix_fmt",
                "rgba",
                "-",
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;

        // La frame fait 3,24 Mio : un tuyau non lu bloquerait FFmpeg.
        let mut stdout = child.stdout.take()?;
        let (tx, rx) = channel();
        thread::spawn(move || {
            let mut data = Vec::new();
            let _ = std::io::copy(&mut stdout, &mut data);
            let _ = tx.send(data);
        });

        let deadline = Instant::now() + DEADLINE;
        loop {
            match child.try_wait() {
                Ok(Some(status)) => {
                    let data = rx.recv_timeout(Duration::from_secs(2)).ok()?;
                    return (status.success() && data.len() == SIDE * SIDE * 4).then_some(data);
                }
                Ok(None) if Instant::now() < deadline => {
                    thread::sleep(Duration::from_millis(50));
                }
                _ => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return None;
                }
            }
        }
    };

    // Une seconde évite souvent la première image noire ; les clips très
    // courts retombent sur la toute première image.
    let rgba = frame("1").or_else(|| frame("0"))?;

    Some(PreviewData::Image {
        width: SIDE,
        height: SIDE,
        rgba,
    })
}

/// Aperçu textuel des formats Office Open XML (docx, xlsx, pptx) sans dépendre
/// d'Office : le contenu est extrait du zip et rendu comme du texte.
fn office_preview(path: &Path) -> Option<PreviewData> {
    let extension = path
        .extension()
        .map(|ext| ext.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let family = match extension.as_str() {
        "docx" | "docm" | "dotx" | "dotm" => "docx",
        "xlsx" | "xlsm" | "xltx" | "xltm" => "xlsx",
        "pptx" | "pptm" | "ppsx" | "ppsm" | "potx" | "potm" => "pptx",
        _ => return None,
    };

    let file = std::fs::File::open(path).ok()?;
    let mut archive = zip::ZipArchive::new(file).ok()?;

    let text = match family {
        "docx" => {
            let xml = read_zip_entry(&mut archive, "word/document.xml")?;
            docx_text(&xml)
        }
        "xlsx" => {
            let shared = read_zip_entry(&mut archive, "xl/sharedStrings.xml").unwrap_or_default();
            let sheet = first_worksheet_name(&mut archive)?;
            let xml = read_zip_entry(&mut archive, &sheet)?;
            xlsx_text(&shared, &xml)
        }
        "pptx" => pptx_text(&mut archive),
        _ => None,
    }?;

    finish_office_text(text)
}

fn read_zip_entry<R: Read + Seek>(archive: &mut zip::ZipArchive<R>, name: &str) -> Option<String> {
    let mut entry = archive.by_name(name).ok()?;
    let mut bytes = Vec::new();
    entry
        .by_ref()
        .take(OFFICE_ENTRY_LIMIT + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    if bytes.len() as u64 > OFFICE_ENTRY_LIMIT {
        bytes.truncate(OFFICE_ENTRY_LIMIT as usize);
    }
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

fn first_worksheet_name<R: Read + Seek>(archive: &mut zip::ZipArchive<R>) -> Option<String> {
    let mut names: Vec<String> = archive
        .file_names()
        .filter_map(Result::ok)
        .map(|name| name.into_owned())
        .filter(|name| name.starts_with("xl/worksheets/") && name.ends_with(".xml"))
        .collect();
    names.sort();
    names.into_iter().next()
}

fn docx_text(xml: &str) -> Option<String> {
    let mut paragraphs = Vec::new();
    for paragraph in elements(xml, "w:p") {
        let normalized = paragraph
            .replace("<w:tab/>", "<w:t>\t</w:t>")
            .replace("<w:tab />", "<w:t>\t</w:t>")
            .replace("<w:br/>", "<w:t>\n</w:t>")
            .replace("<w:br />", "<w:t>\n</w:t>");
        let text = tag_texts(&normalized, "w:t").concat();
        let text = text.trim();
        if !text.is_empty() {
            paragraphs.push(text.to_string());
        }
    }
    (!paragraphs.is_empty()).then(|| paragraphs.join("\n"))
}

fn xlsx_text(shared_xml: &str, sheet_xml: &str) -> Option<String> {
    let shared: Vec<String> = elements(shared_xml, "si")
        .into_iter()
        .map(|item| tag_texts(item, "t").concat())
        .collect();

    let mut lines = Vec::new();
    for row in elements(sheet_xml, "row")
        .into_iter()
        .take(OFFICE_ROWS_LIMIT)
    {
        let mut cells: Vec<(usize, String)> = Vec::new();
        for (fallback, cell) in elements(row, "c").into_iter().enumerate() {
            let column = xml_attribute(cell, "r")
                .and_then(|reference| column_index(&reference))
                .unwrap_or(fallback);
            let kind = xml_attribute(cell, "t").unwrap_or_default();
            let value = if kind == "s" {
                tag_texts(cell, "v")
                    .first()
                    .and_then(|index| index.trim().parse::<usize>().ok())
                    .and_then(|index| shared.get(index))
                    .cloned()
                    .unwrap_or_default()
            } else if kind == "inlineStr" {
                tag_texts(cell, "t").concat()
            } else {
                tag_texts(cell, "v").first().cloned().unwrap_or_default()
            };
            let value = value.trim();
            if !value.is_empty() {
                cells.push((column, value.to_string()));
            }
        }
        if cells.is_empty() {
            continue;
        }

        let width = cells.iter().map(|(column, _)| *column).max().unwrap_or(0) + 1;
        let mut line = vec![String::new(); width];
        for (column, value) in cells {
            line[column] = value;
        }
        lines.push(line.join("\t"));
    }

    (!lines.is_empty()).then(|| lines.join("\n"))
}

fn pptx_text<R: Read + Seek>(archive: &mut zip::ZipArchive<R>) -> Option<String> {
    let mut slides: Vec<String> = archive
        .file_names()
        .filter_map(Result::ok)
        .map(|name| name.into_owned())
        .filter(|name| name.starts_with("ppt/slides/slide") && name.ends_with(".xml"))
        .collect();
    slides.sort_by_key(|name| slide_number(name));

    let mut out = String::new();
    for (index, name) in slides.into_iter().take(OFFICE_SLIDES_LIMIT).enumerate() {
        let Some(xml) = read_zip_entry(archive, &name) else {
            continue;
        };
        let text = slide_text(&xml);
        if text.is_empty() {
            continue;
        }
        if !out.is_empty() {
            out.push_str("\n\n");
        }
        out.push_str(&format!("{SLIDE_MARKER}{}\n{}", index + 1, text));
    }

    (!out.is_empty()).then_some(out)
}

fn slide_text(xml: &str) -> String {
    let mut paragraphs = Vec::new();
    for paragraph in elements(xml, "a:p") {
        let normalized = paragraph
            .replace("<a:br/>", "<a:t>\n</a:t>")
            .replace("<a:br />", "<a:t>\n</a:t>");
        let text = tag_texts(&normalized, "a:t").concat();
        let text = text.trim();
        if !text.is_empty() {
            paragraphs.push(text.to_string());
        }
    }
    paragraphs.join("\n")
}

fn slide_number(name: &str) -> usize {
    name.trim_end_matches(".xml")
        .rsplit(|ch: char| !ch.is_ascii_digit())
        .next()
        .and_then(|number| number.parse().ok())
        .unwrap_or(usize::MAX)
}

fn finish_office_text(mut text: String) -> Option<PreviewData> {
    text = text.replace("\r\n", "\n").replace('\r', "\n");
    while text.contains("\n\n\n") {
        text = text.replace("\n\n\n", "\n\n");
    }
    let text = text.trim();
    if text.is_empty() {
        return None;
    }

    let truncated = text.chars().count() > OFFICE_TEXT_LIMIT;
    let text = if truncated {
        text.chars().take(OFFICE_TEXT_LIMIT).collect()
    } else {
        text.to_string()
    };
    Some(PreviewData::Text { text, truncated })
}

/// Éléments XML complets (balise ouvrante incluse) pour un nom de balise donné.
fn elements<'a>(xml: &'a str, tag: &str) -> Vec<&'a str> {
    let open = format!("<{tag}");
    let close = format!("</{tag}>");
    let mut out = Vec::new();
    let mut cursor = 0;

    while let Some(relative) = xml[cursor..].find(&open) {
        let start = cursor + relative;
        let after = start + open.len();
        let boundary = match xml[after..].chars().next() {
            Some('>') => true,
            Some(ch) if ch.is_ascii_whitespace() => true,
            _ => false,
        };
        if !boundary {
            cursor = after;
            continue;
        }

        let Some(end_of_open) = xml[after..].find('>').map(|index| after + index) else {
            break;
        };
        if xml[..=end_of_open].trim_end().ends_with("/>") {
            out.push(&xml[start..=end_of_open]);
            cursor = end_of_open + 1;
            continue;
        }

        let Some(end_of_close) = xml[end_of_open + 1..].find(&close) else {
            break;
        };
        let end = end_of_open + 1 + end_of_close + close.len();
        out.push(&xml[start..end]);
        cursor = end;
    }

    out
}

fn tag_texts(xml: &str, tag: &str) -> Vec<String> {
    let close = format!("</{tag}>");
    elements(xml, tag)
        .into_iter()
        .filter_map(|element| {
            let open_end = element.find('>')?;
            if element[..=open_end].trim_end().ends_with("/>") {
                return None;
            }
            let content_end = element.len().checked_sub(close.len())?;
            (content_end > open_end).then(|| decode_xml_text(&element[open_end + 1..content_end]))
        })
        .collect()
}

fn xml_attribute(element: &str, name: &str) -> Option<String> {
    let head = element.split('>').next()?;
    let key = format!(" {name}=\"");
    let start = head.find(&key)? + key.len();
    let end = head[start..].find('"')? + start;
    Some(decode_xml_text(&head[start..end]))
}

fn column_index(reference: &str) -> Option<usize> {
    let mut index = 0usize;
    let mut found = false;
    for ch in reference.chars() {
        if !ch.is_ascii_alphabetic() {
            break;
        }
        found = true;
        index = index * 26 + (ch.to_ascii_uppercase() as usize - 'A' as usize + 1);
    }
    found.then(|| index - 1)
}

fn decode_xml_text(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;

    while let Some(start) = rest.find('&') {
        out.push_str(&rest[..start]);
        let Some(end) = rest[start..].find(';').map(|index| start + index) else {
            out.push_str(&rest[start..]);
            return out;
        };
        let entity = &rest[start + 1..end];
        match entity {
            "amp" => out.push('&'),
            "lt" => out.push('<'),
            "gt" => out.push('>'),
            "quot" => out.push('"'),
            "apos" => out.push('\''),
            _ if entity.starts_with("#x") || entity.starts_with("#X") => {
                if let Ok(code) = u32::from_str_radix(&entity[2..], 16) {
                    if let Some(ch) = char::from_u32(code) {
                        out.push(ch);
                    }
                }
            }
            _ if entity.starts_with('#') => {
                if let Ok(code) = entity[1..].parse::<u32>() {
                    if let Some(ch) = char::from_u32(code) {
                        out.push(ch);
                    }
                }
            }
            _ => {
                out.push('&');
                out.push_str(entity);
                out.push(';');
            }
        }
        rest = &rest[end + 1..];
    }

    out.push_str(rest);
    out
}

fn decode_image(path: &Path) -> Option<PreviewData> {
    // Borne la mémoire avant décodage : une image piégée (petit fichier,
    // dimensions énormes) ne doit pas faire tomber l'application.
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(20_000);
    limits.max_image_height = Some(20_000);
    limits.max_alloc = Some(256 * 1024 * 1024);
    let mut reader = image::ImageReader::open(path)
        .ok()?
        .with_guessed_format()
        .ok()?;
    reader.limits(limits);
    let image = reader.decode().ok()?;
    let thumbnail = image.thumbnail(1200, 900);
    let rgba = thumbnail.to_rgba8();
    let (width, height) = rgba.dimensions();

    Some(PreviewData::Image {
        width: width as usize,
        height: height as usize,
        rgba: rgba.into_raw(),
    })
}

fn read_text(path: &Path) -> Option<PreviewData> {
    let mut file = std::fs::File::open(path).ok()?;
    let mut buffer = Vec::new();
    file.by_ref()
        .take(TEXT_LIMIT + 1)
        .read_to_end(&mut buffer)
        .ok()?;

    let truncated = buffer.len() as u64 > TEXT_LIMIT;
    if truncated {
        buffer.truncate(TEXT_LIMIT as usize);
    }

    // Certains fichiers texte Windows sont en UTF-16.
    let text = if buffer.starts_with(&[0xFF, 0xFE]) || buffer.starts_with(&[0xFE, 0xFF]) {
        let (little_endian, body) = if buffer.starts_with(&[0xFF, 0xFE]) {
            (true, &buffer[2..])
        } else {
            (false, &buffer[2..])
        };
        let units: Vec<u16> = body
            .chunks_exact(2)
            .map(|pair| {
                if little_endian {
                    u16::from_le_bytes([pair[0], pair[1]])
                } else {
                    u16::from_be_bytes([pair[0], pair[1]])
                }
            })
            .collect();
        String::from_utf16_lossy(&units)
    } else {
        String::from_utf8_lossy(&buffer).into_owned()
    };

    Some(PreviewData::Text { text, truncated })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn docx_text_keeps_paragraphs_and_entities() {
        let xml = r#"<w:document><w:body>
            <w:p><w:r><w:t>Bonjour &amp; bienvenue</w:t></w:r></w:p>
            <w:p><w:r><w:t>Deuxième paragraphe</w:t></w:r></w:p>
        </w:body></w:document>"#;
        assert_eq!(
            docx_text(xml).as_deref(),
            Some("Bonjour & bienvenue\nDeuxième paragraphe")
        );
    }

    #[test]
    fn xlsx_text_resolves_shared_strings_and_columns() {
        let shared = r#"<sst>
            <si><t>Nom</t></si>
            <si><t>Valeur</t></si>
        </sst>"#;
        let sheet = r#"<worksheet><sheetData>
            <row r="1">
                <c r="A1" t="s"><v>0</v></c>
                <c r="B1" t="s"><v>1</v></c>
            </row>
            <row r="2">
                <c r="A2"><v>42</v></c>
                <c r="B2" t="inlineStr"><is><t>Oui</t></is></c>
            </row>
        </sheetData></worksheet>"#;

        assert_eq!(
            xlsx_text(shared, sheet).as_deref(),
            Some("Nom\tValeur\n42\tOui")
        );
    }

    #[test]
    fn pptx_text_keeps_slide_paragraphs() {
        let xml = r#"<p:sld><p:cSld><p:spTree>
            <p:sp><p:txBody>
                <a:p><a:r><a:t>Titre</a:t></a:r></a:p>
                <a:p><a:r><a:t>Détail</a:t></a:r></a:p>
            </p:txBody></p:sp>
        </p:spTree></p:cSld></p:sld>"#;
        assert_eq!(slide_text(xml), "Titre\nDétail");
    }

    #[test]
    fn office_helpers_decode_references_and_entities() {
        assert_eq!(column_index("A1"), Some(0));
        assert_eq!(column_index("B7"), Some(1));
        assert_eq!(column_index("AA2"), Some(26));
        assert_eq!(decode_xml_text("caf&#233; &amp; th&#xE9;"), "café & thé");
    }

    #[test]
    fn office_preview_reads_a_docx_zip() {
        use std::io::Write;

        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("filedater-preview-{stamp}.docx"));

        {
            let file = std::fs::File::create(&path).unwrap();
            let mut zip = zip::ZipWriter::new(file);
            zip.start_file(
                "word/document.xml",
                zip::write::SimpleFileOptions::default(),
            )
            .unwrap();
            zip.write_all(
                r#"<w:document><w:body><w:p><w:r><w:t>Aperçu depuis un zip</w:t></w:r></w:p></w:body></w:document>"#
                    .as_bytes(),
            )
            .unwrap();
            zip.finish().unwrap();
        }

        let preview = office_preview(&path);
        let _ = std::fs::remove_file(&path);
        match preview {
            Some(PreviewData::Text { text, truncated }) => {
                assert_eq!(text, "Aperçu depuis un zip");
                assert!(!truncated);
            }
            _ => panic!("aperçu docx attendu"),
        }
    }

    #[test]
    fn decode_image_returns_a_thumbnail() {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("filedater-preview-{stamp}.png"));
        image::save_buffer(&path, &[255, 0, 0, 255], 1, 1, image::ColorType::Rgba8).unwrap();

        let preview = decode_image(&path);
        let _ = std::fs::remove_file(&path);
        match preview {
            Some(PreviewData::Image {
                width,
                height,
                rgba,
            }) => {
                assert!(width > 0 && height > 0);
                assert_eq!(rgba.len(), width * height * 4);
            }
            _ => panic!("aperçu image attendu"),
        }
    }

    #[cfg(not(windows))]
    #[test]
    fn video_frame_gives_up_on_unreadable_file() {
        // Fichier absent : FFmpeg échoue, le watchdog ne doit pas raccrocher.
        let start = std::time::Instant::now();
        let frame = video_frame(std::path::Path::new("/tmp/filedater-missing.mp4"));
        assert!(frame.is_none());
        assert!(start.elapsed() < std::time::Duration::from_secs(10));
    }
}
