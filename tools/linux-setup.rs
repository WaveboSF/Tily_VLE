#[allow(dead_code)]
#[path = "../src/language.rs"]
mod language;
#[allow(dead_code)]
#[path = "../src/look.rs"]
mod look;
#[allow(dead_code)]
#[path = "../src/model.rs"]
mod model;

use eframe::egui::*;
use language::tr;
use std::{
    env,
    fs::{self, File, Permissions},
    io::{self, Write},
    os::unix::fs::{MetadataExt, PermissionsExt},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
use tempfile::{NamedTempFile, TempDir};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const ARCHIVE: &[u8] = include_bytes!(env!("TILY_ARCHIVE", "Build with tools/build-linux-run.sh"));
const DIGEST: &str = env!("TILY_DIGEST", "Build with tools/build-linux-run.sh");

fn unpack(bytes: &[u8], dir: &Path) -> io::Result<PathBuf> {
    let archive = dir.join("package.tar.gz");
    fs::write(&archive, bytes)?;
    let hash = Command::new("/usr/bin/sha256sum")
        .stdin(File::open(&archive)?)
        .output()?;
    if !hash.status.success() || hash.stdout.get(..64) != Some(DIGEST.as_bytes()) {
        return Err(io::Error::other(tr(
            "Package checksum mismatch.",
            "Die Prüfsumme des Pakets stimmt nicht.",
        )));
    }
    let status = Command::new("/usr/bin/tar")
        .current_dir(dir)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .args([
            "--no-same-owner",
            "--no-same-permissions",
            "-xzf",
            "package.tar.gz",
        ])
        .status()?;
    let root = dir.join(format!("Tily_VLE-{VERSION}-linux-x86_64"));
    if !status.success() || !root.join("tily-vle").is_file() {
        return Err(io::Error::other(tr(
            "Could not unpack Tily_VLE.",
            "Tily_VLE konnte nicht entpackt werden.",
        )));
    }
    Ok(root)
}

struct Paths {
    bin: PathBuf,
    data: PathBuf,
    desktop: Option<PathBuf>,
}

impl Paths {
    fn current() -> io::Result<Self> {
        let home = PathBuf::from(env::var_os("HOME").unwrap_or_default());
        if !home.is_absolute() || home == Path::new("/") || fs::metadata("/proc/self")?.uid() == 0 {
            return Err(io::Error::other(tr(
                "Run setup as a regular user.",
                "Bitte als normaler Benutzer ausführen.",
            )));
        }
        let data = env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .unwrap_or_else(|| home.join(".local/share"));
        let desktop = Command::new("/usr/bin/xdg-user-dir")
            .arg("DESKTOP")
            .output()
            .ok()
            .filter(|o| o.status.success())
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .map(|s| PathBuf::from(s.trim_end_matches('\n')))
            .unwrap_or_else(|| home.join("Desktop"));
        let desktop =
            (desktop.is_absolute() && desktop != home && desktop.is_dir()).then_some(desktop);
        Ok(Self {
            bin: home.join(".local/bin/tily-vle"),
            data,
            desktop,
        })
    }

    fn launcher(&self, source: &str) -> io::Result<String> {
        let path = self
            .bin
            .to_str()
            .filter(|s| !s.chars().any(char::is_control))
            .ok_or_else(|| {
                io::Error::other(tr("Unsupported path.", "Nicht unterstützter Pfad."))
            })?;
        let mut quoted = String::new();
        for ch in path.chars() {
            if matches!(ch, '\\' | '"' | '$' | '`') {
                quoted.push('\\');
            }
            if ch == '%' {
                quoted.push('%');
            }
            quoted.push(ch);
        }
        let exec = format!("Exec=\"{}\"", quoted.replace('\\', "\\\\"));
        Ok(source.replace("Exec=tily-vle\n", &format!("{exec}\n")))
    }
}

struct Change {
    target: PathBuf,
    next: NamedTempFile,
    backup: Option<NamedTempFile>,
}

fn stage(target: PathBuf, bytes: &[u8], executable: bool) -> io::Result<Change> {
    let dir = target.parent().unwrap();
    fs::create_dir_all(dir)?;
    let backup = match target.symlink_metadata() {
        Ok(meta) if meta.is_file() => {
            let mut file = NamedTempFile::new_in(dir)?;
            io::copy(&mut File::open(&target)?, &mut file)?;
            file.as_file().set_permissions(meta.permissions())?;
            Some(file)
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(e) => return Err(e),
        _ => {
            return Err(io::Error::other(format!(
                "{} {}",
                tr("Cannot replace", "Kann nicht ersetzt werden"),
                target.display()
            )));
        }
    };
    let mut next = NamedTempFile::new_in(dir)?;
    next.write_all(bytes)?;
    next.as_file()
        .set_permissions(Permissions::from_mode(if executable {
            0o755
        } else {
            0o644
        }))?;
    next.as_file().sync_all()?;
    Ok(Change {
        target,
        next,
        backup,
    })
}

fn commit(changes: Vec<Change>) -> io::Result<()> {
    let mut applied: Vec<(PathBuf, Option<NamedTempFile>)> = Vec::new();
    for Change {
        target,
        next,
        backup,
    } in changes
    {
        if let Err(e) = next.persist(&target) {
            let mut message = format!("{} — {}", target.display(), e.error);
            for (dest, old) in applied.into_iter().rev() {
                let result = if let Some(file) = old {
                    file.persist(&dest).map(|_| ()).map_err(|e| {
                        let _ = e.file.keep();
                        e.error
                    })
                } else {
                    fs::remove_file(&dest)
                };
                if let Err(err) = result {
                    message.push_str(&format!("\n{} — {err}", dest.display()));
                }
            }
            return Err(io::Error::other(message));
        }
        applied.push((target, backup));
    }
    Ok(())
}

fn stage_tree(src: &Path, dest: &Path, changes: &mut Vec<Change>) -> io::Result<()> {
    for item in fs::read_dir(src)? {
        let item = item?;
        let path = dest.join(item.file_name());
        if item.file_type()?.is_dir() {
            stage_tree(&item.path(), &path, changes)?;
        } else if item.file_type()?.is_file() {
            changes.push(stage(path, &fs::read(item.path())?, false)?);
        } else {
            return Err(io::Error::other("Invalid package entry"));
        }
    }
    Ok(())
}

fn install(paths: &Paths, shortcut: bool) -> io::Result<()> {
    let temp = TempDir::new()?;
    let root = unpack(ARCHIVE, temp.path())?;
    let bin_dir = paths.bin.parent().unwrap();
    fs::create_dir_all(bin_dir)?;
    let lock = File::open(bin_dir)?;
    lock.try_lock().map_err(|_| {
        io::Error::other(tr(
            "Setup is already running.",
            "Die Installation läuft bereits.",
        ))
    })?;
    let mut changes = Vec::new();
    let docs = paths.data.join("doc/tily-vle");
    for name in ["README.md", "LICENSE", "NOTICE.md"] {
        changes.push(stage(docs.join(name), &fs::read(root.join(name))?, false)?);
    }
    for dir in ["docs", "legal", "icons"] {
        stage_tree(&root.join(dir), &docs.join(dir), &mut changes)?;
    }
    for size in [256, 512] {
        let icon = paths.data.join(format!(
            "icons/hicolor/{size}x{size}/apps/tily-vle-toucan.png"
        ));
        changes.push(stage(
            icon,
            &fs::read(root.join(format!("icons/tily-vle-{size}.png")))?,
            false,
        )?);
    }
    let entry = paths.launcher(&fs::read_to_string(root.join("tily-vle.desktop"))?)?;
    let menu = paths.data.join("applications/tily-vle.desktop");
    changes.push(stage(menu.clone(), entry.as_bytes(), false)?);
    if shortcut && let Some(dir) = &paths.desktop {
        let desk = dir.join("tily-vle.desktop");
        if desk != menu && fs::read_link(&desk).ok().as_ref() != Some(&menu) {
            changes.push(stage(desk, entry.as_bytes(), true)?);
        }
    }
    changes.push(stage(
        paths.bin.clone(),
        &fs::read(root.join("tily-vle"))?,
        true,
    )?);
    commit(changes)
}

struct Setup {
    paths: io::Result<Paths>,
    theme: look::Theme,
    icon: TextureHandle,
    shortcut: bool,
    installed: bool,
    error: Option<String>,
}

impl Setup {
    fn new(ctx: &Context) -> Self {
        look::fonts(ctx);
        let theme = look::Theme::read(ctx);
        theme.setup(ctx);
        let icon = look::icon();
        let image = ColorImage::from_rgba_unmultiplied(
            [icon.width as usize, icon.height as usize],
            &icon.rgba,
        );
        Self {
            paths: Paths::current(),
            theme,
            icon: ctx.load_texture("tily", image, TextureOptions::LINEAR),
            shortcut: true,
            installed: false,
            error: None,
        }
    }
}

impl eframe::App for Setup {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        use look::{at, bold, label, text};
        let t = self.theme;
        let r = ui.max_rect();
        let w = r.width();
        let p = ui.painter().clone();
        let close = || ui.ctx().send_viewport_cmd(ViewportCommand::Close);
        if ui.input(|i| i.key_pressed(Key::Escape)) {
            close();
        }
        p.rect_filled(r, 0, t.bg);
        let header = at(0., 0., w, 115.);
        p.rect_filled(header, 0, t.panel);
        p.add(look::metal(&p, header, 0));
        p.hline(0.0..=w, 115., Stroke::new(1., t.edge));
        p.image(
            self.icon.id(),
            at(24., 19., 76., 76.),
            at(0., 0., 1., 1.),
            Color32::WHITE,
        );
        label(&p, pos2(117., 41.), "Tily_VLE", bold(29.), t.ink);
        label(
            &p,
            pos2(118., 77.),
            &format!("Linux   ·   KDE Plasma   ·   {VERSION}"),
            text(15.),
            t.accent,
        );
        let ctx = ui.ctx().clone();
        let footer = r.bottom() - 62.;
        let cancel = if self.installed || self.paths.is_err() {
            tr("Close", "Schließen")
        } else {
            tr("Cancel", "Abbrechen")
        };
        if t.button(ui, at(w - 304., footer, 114., 39.), cancel, false)
            .clicked()
        {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
        let content = at(26., 135., w - 52., footer - 151.);
        let paths = match &self.paths {
            Ok(p) => p,
            Err(error) => {
                ui.scope_builder(UiBuilder::new().max_rect(content), |ui| {
                    ui.label(error.to_string());
                });
                return;
            }
        };
        let update = paths.bin.exists();
        let title = if self.installed {
            tr("Launch Tily_VLE", "Tily_VLE starten")
        } else if update {
            tr("Update", "Aktualisieren")
        } else {
            tr("Install", "Installieren")
        };
        ui.scope_builder(UiBuilder::new().max_rect(content), |ui| {
            ScrollArea::vertical().max_height(content.height()).show(ui, |ui| {
                if self.installed {
                    ui.heading(tr("Tily_VLE is ready", "Tily_VLE ist startklar"));
                    ui.label(tr(
                        "Launch the editor here or open it later from the application menu.",
                        "Öffne den Editor jetzt oder später über das Anwendungsmenü.",
                    ));
                    ui.label(tr(
                        "To apply layouts directly in KDE Plasma, install and enable KZones separately.",
                        "Für die direkte Übernahme von Layouts in KDE Plasma muss KZones separat installiert und aktiviert sein.",
                    ));
                } else {
                    ui.heading(if update {
                        tr("Update Tily_VLE", "Tily_VLE aktualisieren")
                    } else {
                        tr("Install Tily_VLE", "Tily_VLE installieren")
                    });
                    ui.label(tr(
                        "Installs the app and its menu entry for your account only.",
                        "Installiert die App und den Menüeintrag für dein Benutzerkonto.",
                    ));
                    ui.label(RichText::new(paths.bin.display().to_string()).monospace().color(t.muted));
                    if paths.desktop.is_some() {
                        ui.checkbox(&mut self.shortcut, tr(
                            "Create or update desktop shortcut",
                            "Desktop-Verknüpfung anlegen oder aktualisieren",
                        ));
                    }
                    ui.label(RichText::new(tr(
                        "Your layouts and KZones configuration stay unchanged.",
                        "Deine Layouts und KZones-Einstellungen bleiben erhalten.",
                    )).size(13.).color(t.muted));
                }
                if let Some(message) = &self.error {
                    ui.colored_label(ui.visuals().error_fg_color, message);
                }
            });
        });
        if t.button(ui, at(w - 178., footer, 152., 39.), title, true)
            .clicked()
        {
            self.error = None;
            if self.installed {
                match Command::new(&paths.bin)
                    .current_dir(paths.bin.parent().unwrap())
                    .stdin(Stdio::null())
                    .spawn()
                {
                    Ok(_) => ctx.send_viewport_cmd(ViewportCommand::Close),
                    Err(e) => self.error = Some(e.to_string()),
                }
            } else {
                match install(paths, self.shortcut) {
                    Ok(()) => self.installed = true,
                    Err(e) => self.error = Some(e.to_string()),
                }
            }
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    match env::args_os().nth(1).as_deref().and_then(|a| a.to_str()) {
        Some("--version") => {
            println!("Tily_VLE Setup {VERSION}");
            return Ok(());
        }
        Some("--check") => {
            let temp = TempDir::new()?;
            unpack(ARCHIVE, temp.path())?;
            println!("Tily_VLE {VERSION}  SHA-256 {DIGEST}  OK");
            return Ok(());
        }
        None => (),
        _ => return Err("Usage: Tily_VLE-Setup.run [--version|--check]".into()),
    }
    let opts = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_app_id("tily-vle-setup")
            .with_icon(look::icon())
            .with_inner_size([570., 410.])
            .with_min_inner_size([500., 390.]),
        ..Default::default()
    };
    eframe::run_native(
        "Tily_VLE Setup",
        opts,
        Box::new(|cc| Ok(Box::new(Setup::new(&cc.egui_ctx)))),
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    #[test]
    fn install_then_update_preserves_layouts() -> io::Result<()> {
        let home = TempDir::new()?;
        let root = home.path().join("Test profile");
        let desktop = root.join("Schreibtisch");
        fs::create_dir_all(&desktop)?;
        let paths = Paths {
            bin: root.join(".local/bin/tily-vle"),
            data: root.join(".local/share"),
            desktop: Some(desktop.clone()),
        };
        let layout = root.join("layout.json");
        fs::write(&layout, b"saved layout")?;
        let link = desktop.join("tily-vle.desktop");
        let menu = paths.data.join("applications/tily-vle.desktop");
        install(&paths, false)?;
        assert!(!link.exists());
        assert!(fs::read_to_string(&menu)?.contains(&format!("Exec=\"{}\"", paths.bin.display())));
        assert!(
            paths
                .data
                .join("doc/tily-vle/legal/THIRD-PARTY.txt")
                .is_file()
        );
        assert!(
            paths
                .data
                .join("icons/hicolor/512x512/apps/tily-vle-toucan.png")
                .is_file()
        );
        let installed = fs::read(&paths.bin)?;
        fs::write(&paths.bin, b"previous build")?;
        fs::write(&link, b"old desktop launcher")?;
        install(&paths, true)?;
        assert_eq!(fs::read(&layout)?, b"saved layout");
        assert_eq!(fs::read(&paths.bin)?, installed);
        assert_eq!(fs::read(&link)?, fs::read(&menu)?);
        for file in [link, paths.bin] {
            assert_ne!(file.metadata()?.mode() & 0o100, 0);
        }
        Ok(())
    }

    #[test]
    fn reject_modified_archive() -> io::Result<()> {
        let dir = TempDir::new()?;
        assert!(unpack(b"wrong package", dir.path()).is_err());
        Ok(())
    }

    #[test]
    fn refuse_unrelated_symlink() -> io::Result<()> {
        let dir = TempDir::new()?;
        let link = dir.path().join("tily-vle");
        let other = dir.path().join("other");
        fs::write(&other, b"untouched")?;
        symlink(&other, &link)?;
        assert!(stage(link, b"new", true).is_err());
        assert_eq!(fs::read(other)?, b"untouched");
        Ok(())
    }

    #[test]
    fn failed_replacement_restores_previous_files() -> io::Result<()> {
        let dir = TempDir::new()?;
        let old = dir.path().join("old");
        let new = dir.path().join("new");
        let blocked = dir.path().join("blocked");
        fs::write(&old, b"original")?;
        let changes = vec![
            stage(old.clone(), b"replacement", false)?,
            stage(new.clone(), b"extra", false)?,
            stage(blocked.clone(), b"blocked", false)?,
        ];
        fs::create_dir(&blocked)?;
        assert!(commit(changes).is_err());
        assert_eq!(fs::read(old)?, b"original");
        assert!(!new.exists());
        Ok(())
    }
}
