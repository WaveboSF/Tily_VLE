use crate::{
    model::{Layout, Screen, decode},
    tr,
};
use std::{
    env,
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;

#[derive(Clone, Debug)]
pub struct Display {
    pub name: String,
    pub screen: Screen,
    pub resolution: Screen,
    pub scale: f64,
    pub dpi: Option<f64>,
}

impl Display {
    pub fn scale_label(&self) -> String {
        let scale = self.scale;
        format!("{:.0} %", scale * 100.)
    }
}

pub fn state() -> PathBuf {
    env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env::var_os("HOME").expect("Missing HOME")).join(".local/share")
        })
        .join("tily-vle")
}

pub fn import(path: &Path) -> Result<Vec<Layout>, String> {
    let meta = fs::metadata(path).map_err(|e| e.to_string())?;
    if !meta.is_file() {
        return Err(tr("Select a regular file", "Bitte eine reguläre Datei wählen").into());
    }
    if meta.len() > 1024 * 1024 {
        return Err(tr("File exceeds 1 MiB", "Datei ist größer als 1 MiB").into());
    }
    decode(&fs::read(path).map_err(|e| e.to_string())?, true)
}

fn save_file(path: &Path, layouts: &[Layout]) -> std::io::Result<()> {
    let mut tmp = NamedTempFile::new_in(path.parent().unwrap_or(Path::new(".")))?;
    serde_json::to_writer_pretty(&mut tmp, layouts)?;
    writeln!(tmp)?;
    tmp.as_file().sync_all()?;
    tmp.persist(path)?;
    Ok(())
}

pub fn export(path: &Path, layouts: &[Layout]) -> Result<(), String> {
    save_file(path, layouts).map_err(|e| e.to_string())
}

pub fn library() -> Result<Vec<Layout>, String> {
    let file = state().join("layouts.json");
    match fs::read(file) {
        Ok(b) if b == b"[]\n" => Ok(vec![]),
        Ok(b) => decode(&b, false),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(vec![]),
        Err(e) => Err(e.to_string()),
    }
}

pub fn lock(dir: &Path) -> Result<File, String> {
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let file = File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(dir.join("write.lock"))
        .map_err(|e| e.to_string())?;
    file.try_lock().map_err(|e| e.to_string())?;
    Ok(file)
}

pub fn store(saved: &mut Vec<Layout>, next: Vec<Layout>) -> Result<(), String> {
    let _lock = lock(&state())?;
    if library()? != *saved {
        return Err(conflict());
    }
    if next.len() > 256 || !next.iter().all(Layout::valid) {
        return Err(tr(
            "Check layout names and library size.",
            "Layoutnamen und Anzahl der Layouts prüfen.",
        )
        .into());
    }
    export(&state().join("layouts.json"), &next)?;
    *saved = next;
    Ok(())
}

pub fn conflict() -> String {
    tr(
        "Layouts changed elsewhere. Reopen the editor.",
        "Layouts wurden anderswo geändert. Bitte den Editor neu öffnen.",
    )
    .into()
}

pub fn preferences() -> PathBuf {
    crate::look::config().join("tily-vle")
}

use crate::language::Language;

pub fn load_language(config: &Path) -> Result<Language, String> {
    let path = config.join("language");
    match fs::read_to_string(path) {
        Ok(code) => match code.trim() {
            "auto" => return Ok(Language::Auto),
            "de" => return Ok(Language::German),
            "en" => return Ok(Language::English),
            "fr" => return Ok(Language::French),
            "es" => return Ok(Language::Spanish),
            _ => {}
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Language::Auto),
        Err(_) => {}
    }
    Err(tr(
        "Cannot read the language preference.",
        "Die Spracheinstellung konnte nicht gelesen werden.",
    )
    .into())
}

pub fn save_language(dir: &Path, language: Language) -> Result<(), String> {
    let code = match language {
        Language::Auto => "auto",
        Language::German => "de",
        Language::English => "en",
        Language::French => "fr",
        Language::Spanish => "es",
    };
    let write = || -> std::io::Result<()> {
        fs::create_dir_all(dir)?;
        let mut tmp = NamedTempFile::new_in(dir)?;
        writeln!(tmp, "{code}")?;
        tmp.as_file().sync_all()?;
        tmp.persist(dir.join("language"))?;
        Ok(())
    };
    write().map_err(|e| {
        format!(
            "{} {e}",
            tr(
                "Cannot save the language preference.",
                "Die Spracheinstellung konnte nicht gespeichert werden."
            )
        )
    })
}
