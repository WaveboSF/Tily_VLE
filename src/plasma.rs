use crate::{
    model::{Layout, Screen, decode},
    tr,
};
use serde::Deserialize;
use std::{
    env,
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
    process::Command,
    thread,
    time::Duration,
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

#[derive(Deserialize)]
struct Outputs {
    outputs: Vec<Output>,
}
#[derive(Deserialize)]
struct Output {
    name: String,
    enabled: bool,
    size: Option<Size>,
    scale: f64,
    rotation: u32,
    #[serde(rename = "sizeMM")]
    mm: Option<Size>,
}
#[derive(Deserialize)]
struct Size {
    width: f64,
    height: f64,
}

fn monitors(s: &str) -> Result<Vec<Display>, String> {
    let data: Outputs = serde_json::from_str(s).map_err(|e| e.to_string())?;
    let mut list = vec![];
    for o in data.outputs.into_iter().filter(|o| o.enabled) {
        let Some(size) = o.size else { continue };
        if size.width <= 0. || size.height <= 0. || o.scale <= 0. {
            continue;
        }
        let dpi =
            o.mm.filter(|mm| mm.width > 0. && mm.height > 0.)
                .map(|mm| size.width.hypot(size.height) * 25.4 / mm.width.hypot(mm.height));
        let mut resolution = Screen {
            w: size.width,
            h: size.height,
        };
        if matches!(o.rotation, 2 | 8) {
            std::mem::swap(&mut resolution.w, &mut resolution.h);
        }
        list.push(Display {
            name: o.name,
            screen: Screen {
                w: (resolution.w / o.scale).round(),
                h: (resolution.h / o.scale).round(),
            },
            resolution,
            scale: o.scale,
            dpi,
        });
    }
    Ok(list)
}

pub fn displays() -> Vec<Display> {
    run("kscreen-doctor", &["-j"])
        .and_then(|s| monitors(&s))
        .unwrap_or_default()
}

fn run(name: &str, args: &[&str]) -> Result<String, String> {
    let mut c = Command::new("timeout");
    c.args(["10s", name]).args(args);
    if name.ends_with("config6") {
        c.env("QT_QPA_PLATFORM", "offscreen");
    }
    let output = c.output().map_err(|e| format!("{name}: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "{name} ({}): {}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
                .trim()
                .chars()
                .take(350)
                .collect::<String>()
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().into())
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

fn lock(dir: &Path) -> Result<File, String> {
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

fn bus(method: &str) -> Result<String, String> {
    let mut args = vec![
        "--user",
        "call",
        "org.kde.KWin",
        "/Scripting",
        "org.kde.kwin.Scripting",
        method,
    ];
    if method != "start" {
        args.extend(["s", "kzones"]);
    }
    run("busctl", &args)
}

const CONFIG: [&str; 6] = [
    "--file",
    "kwinrc",
    "--group",
    "Script-kzones",
    "--key",
    "layoutsJson",
];

pub fn read() -> Result<Vec<Layout>, String> {
    let mut args = CONFIG.to_vec();
    args.extend(["--default", "__tily_missing__"]);
    let raw = run("kreadconfig6", &args)?;
    if raw == "__tily_missing__" {
        args[7] = "__tily_absent__";
        if run("kreadconfig6", &args)? == "__tily_absent__" {
            return Ok(Vec::new());
        }
    }
    decode(raw.as_bytes(), false)
}

fn conflict() -> String {
    tr(
        "Layouts changed elsewhere. Reopen the editor.",
        "Layouts wurden anderswo geändert. Bitte den Editor neu öffnen.",
    )
    .into()
}

trait Backend {
    fn loaded(&self) -> Result<bool, String>;
    fn read(&self) -> Result<Vec<Layout>, String>;
    fn write(&self, data: &[Layout]) -> Result<(), String>;
    fn restart(&self) -> Result<(), String>;
}

pub fn running() -> Result<bool, String> {
    KWin.loaded()
}

struct KWin;
impl KWin {
    fn wait(&self, expected: bool) -> Result<(), String> {
        for _ in 0..30 {
            if self.loaded()? == expected {
                return Ok(());
            }
            thread::sleep(Duration::from_millis(100));
        }
        Err(tr(
            "KZones reload timed out",
            "Zeitüberschreitung beim Neuladen von KZones",
        )
        .into())
    }
}
impl Backend for KWin {
    fn loaded(&self) -> Result<bool, String> {
        Ok(bus("isScriptLoaded")? == "b true")
    }
    fn read(&self) -> Result<Vec<Layout>, String> {
        read()
    }
    fn write(&self, data: &[Layout]) -> Result<(), String> {
        if data.is_empty() {
            let mut args = CONFIG.to_vec();
            args.push("--delete");
            return run("kwriteconfig6", &args).map(|_| ());
        }
        let raw = serde_json::to_string(data).map_err(|e| e.to_string())?;
        if raw.len() > 120_000 {
            return Err(tr("Layout too large", "Layout zu groß").into());
        }
        let mut args = CONFIG.to_vec();
        args.push(&raw);
        run("kwriteconfig6", &args)?;
        Ok(())
    }
    fn restart(&self) -> Result<(), String> {
        if self.loaded()? {
            if bus("unloadScript")? != "b true" {
                return Err(tr(
                    "KZones unload failed",
                    "KZones konnte nicht entladen werden",
                )
                .into());
            }
            self.wait(false)?;
        }
        bus("start")?;
        self.wait(true)
    }
}

fn transfer(
    api: &impl Backend,
    dir: &Path,
    expected: &[Layout],
    next: &[Layout],
) -> Result<(), String> {
    if next.is_empty() || !next.iter().all(Layout::valid) {
        return Err(tr("Invalid layout", "Ungültiges Layout").into());
    }
    let _guard = lock(dir)?;
    if !api.loaded()? {
        return Err(tr(
            "Enable KZones in System Settings first.",
            "Bitte KZones in den Systemeinstellungen aktivieren.",
        )
        .into());
    }
    let old = api.read()?;
    if old != expected {
        return Err(conflict());
    }
    let backup_path = if old.is_empty() {
        None
    } else {
        let mut backup = tempfile::Builder::new()
            .prefix("before-")
            .suffix(".json")
            .tempfile_in(dir)
            .map_err(|e| e.to_string())?;
        serde_json::to_writer_pretty(&mut backup, &old).map_err(|e| e.to_string())?;
        backup.as_file().sync_all().map_err(|e| e.to_string())?;
        let (_, path) = backup.keep().map_err(|e| e.to_string())?;
        Some(path)
    };
    if api.read()? != old {
        return Err(conflict());
    }
    let verify = |desired: &[Layout]| -> Result<(), String> {
        if api.read()? != desired {
            return Err(tr(
                "KZones readback mismatch",
                "Die gespeicherten KZones-Werte weichen ab",
            )
            .into());
        }
        api.restart()?;
        if api.read()? != desired || !api.loaded()? {
            return Err(tr(
                "KZones verification failed",
                "Prüfung der KZones-Konfiguration fehlgeschlagen",
            )
            .into());
        }
        Ok(())
    };
    if let Err(error) = api.write(next).and_then(|()| verify(next)) {
        let restore = || -> Result<(), String> {
            let current = api.read()?;
            if current != old && current != next {
                return Err(conflict());
            }
            if current != old {
                api.write(&old)?;
            }
            verify(&old)
        };
        return match restore() {
            Ok(()) => Err(format!(
                "{}  {error}",
                tr(
                    "Previous layout restored.",
                    "Vorheriges Layout wiederhergestellt."
                )
            )),
            Err(why) => {
                let mut message = format!(
                    "{error} · {} {why}",
                    tr("Rollback failed.", "Rücknahme fehlgeschlagen.")
                );
                if let Some(path) = backup_path {
                    message.push_str(&format!(
                        " · {} {}",
                        tr("Backup", "Sicherung"),
                        path.display()
                    ));
                }
                Err(message)
            }
        };
    }
    Ok(())
}

pub fn apply(expected: &[Layout], next: &[Layout]) -> Result<(), String> {
    transfer(&KWin, &state().join("backups"), expected, next)
}

pub fn activate(live: &[Layout], chosen: &Layout) -> Vec<Layout> {
    if live.is_empty() {
        return vec![chosen.clone()];
    }
    let mut next = live.to_vec();
    if let Some(i) = next.iter().position(|l| l == chosen) {
        let selected = next.remove(i);
        next.insert(0, selected);
    } else if let Some(first) = next.first_mut() {
        *first = chosen.clone();
    }
    next
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::templates;
    use std::cell::{Cell, RefCell};

    struct Mock {
        data: RefCell<Vec<Layout>>,
        loaded: bool,
        fail: Cell<bool>,
        writes: Cell<usize>,
    }
    impl Mock {
        fn new() -> Self {
            Self {
                data: RefCell::new(templates(3)),
                loaded: true,
                fail: Cell::new(false),
                writes: Cell::new(0),
            }
        }
    }
    impl Backend for Mock {
        fn loaded(&self) -> Result<bool, String> {
            Ok(self.loaded)
        }
        fn read(&self) -> Result<Vec<Layout>, String> {
            Ok(self.data.borrow().clone())
        }
        fn write(&self, data: &[Layout]) -> Result<(), String> {
            self.writes.set(self.writes.get() + 1);
            self.data.replace(data.to_vec());
            Ok(())
        }
        fn restart(&self) -> Result<(), String> {
            if self.fail.replace(false) {
                Err("reload failed".into())
            } else {
                Ok(())
            }
        }
    }

    #[test]
    fn scaling_and_physical_density() {
        let json = r#"{"outputs":[{"name":"screen","enabled":true,"rotation":1,
            "scale":1.25,"size":{"width":3200,"height":1800},
            "sizeMM":{"width":640,"height":360}}]}"#;
        let d = monitors(json).unwrap().remove(0);
        assert_eq!(d.screen, Screen { w: 2560., h: 1440. });
        assert_eq!(d.dpi.unwrap().round(), 127.);
    }

    #[test]
    fn rotated_output_keeps_native_resolution_at_fractional_scale() {
        let json = r#"{"outputs":[{"name":"portrait","enabled":true,"rotation":2,
            "scale":1.5,"size":{"width":2560,"height":1440}}]}"#;
        let d = monitors(json).unwrap().remove(0);
        assert_eq!(d.screen, Screen { w: 960., h: 1707. });
        assert_eq!(d.resolution, Screen { w: 1440., h: 2560. });
        assert!(d.dpi.is_none());
    }

    #[test]
    fn backup_and_new_default_preserve_other_entries() {
        let api = Mock::new();
        let dir = tempfile::tempdir().unwrap();
        let old = api.read().unwrap();
        let next = activate(&old, &templates(4)[2]);
        assert_eq!(&old[1..], &next[1..]);
        transfer(&api, dir.path(), &old, &next).unwrap();
        let file = fs::read_dir(dir.path())
            .unwrap()
            .flatten()
            .map(|f| f.path())
            .find(|p| p.extension().is_some_and(|s| s == "json"))
            .unwrap();
        assert_eq!(import(&file).unwrap(), old);
        assert_eq!(api.read().unwrap(), next);
        assert_eq!(activate(&old, &old[2])[1], old[0]);
    }

    #[test]
    fn write_is_refused_when_stale_or_inactive() {
        let mut api = Mock::new();
        let d = tempfile::tempdir().unwrap();
        assert!(transfer(&api, d.path(), &templates(4), &templates(5)).is_err());
        api.loaded = false;
        assert!(transfer(&api, d.path(), &templates(3), &templates(5)).is_err());
        assert_eq!(api.writes.get(), 0);
    }

    #[test]
    fn first_layout_is_verified_and_never_overwrites_a_new_config() {
        let api = Mock::new();
        let d = tempfile::tempdir().unwrap();
        let next = activate(&[], &templates(4)[2]);
        assert_eq!(next.len(), 1);
        assert!(transfer(&api, d.path(), &[], &next).is_err());
        assert_eq!(api.writes.get(), 0);
        api.data.borrow_mut().clear();
        transfer(&api, d.path(), &[], &next).unwrap();
        assert_eq!(api.read().unwrap(), next);
        assert!(
            !fs::read_dir(d.path())
                .unwrap()
                .flatten()
                .any(|entry| entry.path().extension().is_some_and(|s| s == "json"))
        );
    }

    #[test]
    fn failed_first_reload_restores_missing_key() {
        let api = Mock::new();
        let d = tempfile::tempdir().unwrap();
        api.data.borrow_mut().clear();
        api.fail.set(true);
        assert!(transfer(&api, d.path(), &[], &templates(3)).is_err());
        assert!(api.read().unwrap().is_empty());
        assert_eq!(api.writes.get(), 2);
    }

    #[test]
    fn failed_reload_restores_exact_layout() {
        let api = Mock::new();
        let d = tempfile::tempdir().unwrap();
        api.fail.set(true);
        assert!(transfer(&api, d.path(), &templates(3), &templates(4)).is_err());
        assert_eq!(api.writes.get(), 2);
        assert_eq!(api.read().unwrap(), templates(3));
    }
}
