use crate::{App, Source, model::Layout, plasma, tr};
use eframe::egui::Ui;
use std::process::Command;

#[derive(Debug, PartialEq)]
pub enum Setup {
    Missing,
    Inactive,
    First,
    Error(String),
}

pub fn inspect() -> (Vec<Layout>, Option<Setup>) {
    let layouts = plasma::read();
    let state = match plasma::running() {
        Ok(false) => Some(if installed() { Setup::Inactive } else { Setup::Missing }),
        Err(_) => Some(Setup::Error(tr(
            "KWin is unavailable. Use a KDE Plasma session with busctl and the KDE configuration tools.",
            "KWin ist nicht erreichbar. Für die Übernahme brauchst du KDE Plasma, busctl und die KDE-Konfigurationswerkzeuge.",
        ).into())),
        Ok(true) => match &layouts {
            Ok(list) if list.is_empty() => Some(Setup::First),
            Ok(_) => None,
            Err(e) => Some(Setup::Error(e.clone())),
        },
    };
    (layouts.unwrap_or_default(), state)
}

fn installed() -> bool {
    use std::{env, path::PathBuf};
    let home = env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")));
    let dirs = env::var_os("XDG_DATA_DIRS")
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| "/usr/local/share:/usr/share".into());
    home.into_iter()
        .chain(env::split_paths(&dirs))
        .any(|d| d.is_absolute() && d.join("kwin/scripts/kzones/metadata.json").is_file())
}

fn settings() -> Result<(), String> {
    let mut child = Command::new("kcmshell6")
        .arg("kcm_kwin_scripts")
        .spawn()
        .or_else(|_| {
            Command::new("systemsettings")
                .arg("kcm_kwin_scripts")
                .spawn()
        })
        .map_err(|_| {
            tr(
                "Open System Settings → Window Management → KWin Scripts.",
                "Öffne Systemeinstellungen → Fensterverwaltung → KWin-Skripte.",
            )
            .to_string()
        })?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

impl App {
    pub fn check_kzones(&mut self) {
        (self.live, self.setup) = inspect();
        if matches!(self.selected, Source::Live(_)) {
            self.selected = if self.live.is_empty() {
                Source::Preset(2)
            } else {
                Source::Live(0)
            };
        }
    }

    pub fn setup_dialog(&mut self, ui: &mut Ui) -> Result<bool, String> {
        let Some(state) = &self.setup else {
            return Ok(true);
        };
        ui.heading(tr("Set up KZones", "KZones einrichten"));
        ui.add_space(8.);
        let first = *state == Setup::First;
        match state {
            Setup::First => {
                ui.label(tr(
                    "KZones is running with its defaults. Use this layout as your first saved KZones layout?",
                    "KZones läuft mit den Standardwerten. Dieses Layout als erstes KZones-Layout speichern?",
                ));
                ui.strong(&self.plan(self.selected).name);
                ui.label(tr(
                    "Tily_VLE will save the layout and reload KZones.",
                    "Tily_VLE speichert das Layout und lädt KZones neu.",
                ));
            }
            Setup::Missing => {
                ui.label(tr(
                    "KZones is a separate KWin script. In KWin Scripts, choose Get New…, search for KZones and install it. Enable KZones and click Apply.",
                    "KZones ist ein separates KWin-Skript. Wähle unter KWin-Skripte „Neue holen…“, suche nach KZones und installiere es. Aktiviere KZones und klicke auf „Anwenden“.",
                ));
            }
            Setup::Inactive => {
                ui.label(tr(
                    "KZones is installed. Enable it under KWin Scripts and click Apply.",
                    "KZones ist installiert. Aktiviere es unter KWin-Skripte und klicke auf „Anwenden“.",
                ));
            }
            Setup::Error(e) => {
                ui.label(tr(
                    "Could not verify KZones. No settings were changed.",
                    "KZones konnte nicht geprüft werden. Deine Einstellungen bleiben unverändert.",
                ));
                ui.label(e);
            }
        }
        if !first {
            ui.label(tr(
                "You can still edit, save and export layouts.",
                "Bearbeiten, Speichern und Exportieren geht auch ohne KZones.",
            ));
        }
        ui.add_space(12.);
        ui.horizontal(|ui| -> Result<bool, String> {
            if ui.button(tr("Cancel", "Abbrechen")).clicked() {
                return Ok(true);
            }
            if first {
                if ui
                    .button(tr("Set up KZones", "KZones einrichten"))
                    .clicked()
                {
                    self.start_transfer(ui.ctx())?;
                    return Ok(true);
                }
            } else {
                if ui
                    .button(tr("Open KWin Scripts", "KWin-Skripte öffnen"))
                    .clicked()
                {
                    settings()?;
                }
                if ui.button(tr("Check again", "Erneut prüfen")).clicked() {
                    self.check_kzones();
                    if self.setup.is_none() {
                        self.status = tr("KZones is ready.", "KZones ist bereit.").into();
                        return Ok(true);
                    }
                    ui.ctx().request_repaint();
                }
            }
            Ok(false)
        })
        .inner
    }
}
